use crate::spatial::SpatialUpdate;
use libp2p::{identity, mdns, ping, kad, gossipsub, swarm::{NetworkBehaviour, SwarmEvent}, PeerId};
use std::error::Error;
use std::time::Duration;
use futures::StreamExt;
use tokio::sync::mpsc;
use std::sync::Arc;
use crate::{AppState, Command};
use crate::routing::{MeshPacket, RouteUpdate};

#[derive(NetworkBehaviour)]
pub struct MyBehaviour {
    pub ping: ping::Behaviour,
    pub mdns: mdns::tokio::Behaviour,
    pub kad: kad::Behaviour<kad::store::MemoryStore>,
    pub gossipsub: gossipsub::Behaviour,
}

pub async fn run_mesh(
    local_key: identity::Keypair,
    state: Arc<AppState>,
    mut command_rx: mpsc::Receiver<Command>,
) -> Result<(), Box<dyn Error>> {
    let local_peer_id = PeerId::from(local_key.public());
    let spatial_sync_topic = gossipsub::IdentTopic::new("spatial_sync");

    // Use Distance-Vector routing table and engine from AppState
    let dv_table = Arc::clone(&state.routing_table);
    let routing_engine = Arc::clone(&state.routing_engine);

    let mut swarm = libp2p::SwarmBuilder::with_existing_identity(local_key)
        .with_tokio()
        .with_tcp(
            libp2p::tcp::Config::default(),
            libp2p::noise::Config::new,
            libp2p::yamux::Config::default,
        )?
        .with_behaviour(|key| {
            let store = kad::store::MemoryStore::new(local_peer_id);
            let message_id_fn = |message: &gossipsub::Message| {
                let mut s = std::collections::hash_map::DefaultHasher::new();
                std::hash::Hash::hash(&message.data, &mut s);
                gossipsub::MessageId::from(std::hash::Hasher::finish(&s).to_string())
            };
            let gossipsub_config = gossipsub::ConfigBuilder::default()
                .heartbeat_interval(Duration::from_secs(1))
                .validation_mode(gossipsub::ValidationMode::Strict)
                .message_id_fn(message_id_fn)
                .build()
                .map_err(std::io::Error::other)?;

            let mut gossipsub = gossipsub::Behaviour::new(
                gossipsub::MessageAuthenticity::Signed(key.clone()),
                gossipsub_config,
            )
            .map_err(std::io::Error::other)?;

            // Subscribe to routing topic for packet exchange
            let topic = gossipsub::IdentTopic::new("xrnet-global");
            gossipsub.subscribe(&topic)?;
            let route_topic = gossipsub::IdentTopic::new("xrnet-routing");
            gossipsub.subscribe(&route_topic)?;
            // Subscribe to route update topic to exchange routing table
            let update_topic = gossipsub::IdentTopic::new("xrnet-route-update");

            gossipsub.subscribe(&update_topic)?;
            // Subscribe to the spatial sync topic so BroadcastSpatialUpdate actually arrives
            gossipsub.subscribe(&gossipsub::IdentTopic::new("spatial_sync"))?;

            Ok(MyBehaviour {
                ping: ping::Behaviour::default(),
                mdns: mdns::tokio::Behaviour::new(mdns::Config::default(), local_peer_id)?,
                kad: kad::Behaviour::new(local_peer_id, store),
                gossipsub,
            })
        })?
        .with_swarm_config(|c| c.with_idle_connection_timeout(Duration::from_secs(60)))
        .build();

    swarm.listen_on("/ip4/0.0.0.0/tcp/0".parse()?)?;

    let mut route_advert_interval = tokio::time::interval(Duration::from_secs(30));
    route_advert_interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    eprintln!("[MESH] Initialized multi-hop routing engine with distance-vector protocol.");

    loop {
        tokio::select! {
            Some(cmd) = command_rx.recv() => {
                match cmd {
                    Command::BroadcastSpatialUpdate { splat } => {
                        let update = SpatialUpdate {
                            peer_id: local_peer_id.to_string(),
                            timestamp: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs(),
                            splats: vec![splat]
                        };
                        if let Err(e) = swarm.behaviour_mut().gossipsub.publish(spatial_sync_topic.clone(), serde_json::to_vec(&update).unwrap()) {
                            eprintln!("[SPATIAL/SYNC] Error broadcasting spatial update: {:?}", e);
                        }
                    }
                    Command::PutRecord { key, value } => {
                        let k = kad::RecordKey::new(&key);
                        let record = kad::Record { key: k, value: value.into_bytes(), publisher: None, expires: None };
                        swarm.behaviour_mut().kad.put_record(record, kad::Quorum::One).expect("Failed to put record");
                        eprintln!("[PROTOCOL] Initiated Kademlia PUT for key: {}", key);
                    }
                    Command::SendMessage { topic, message } => {
                        let t = gossipsub::IdentTopic::new(topic);
                        if let Err(e) = swarm.behaviour_mut().gossipsub.publish(t, message.into_bytes()) {
                            eprintln!("[PROTOCOL] Publish error: {:?}", e);
                        }
                    }
                }
            }
            
            // --- Routing advertisements and periodic updates ---
            _ = route_advert_interval.tick() => {
                let (seq, entries) = {
                    let mut table = dv_table.lock().unwrap();
                    let s = table.next_sequence();
                    let e = table.advertisement_entries();
                    (s, e)
                };
                let update = RouteUpdate { 
                    source_peer: local_peer_id.to_string(),
                    sequence_number: seq,
                    entries,
                };
                let update_topic = gossipsub::IdentTopic::new("xrnet-route-update");

                if let Ok(data) = serde_json::to_vec(&update) {
                    if let Err(e) = swarm.behaviour_mut().gossipsub.publish(update_topic, data) {
                        eprintln!("[ROUTE/ADV] Advertisement publish error: {:?}", e);
                    } else {
                        eprintln!("[ROUTE/ADV] Sent {} routing entries (seq={})", update.entries.len(), seq);
                    }
                }
            }
            
            // --- Main event loop ---
            event = swarm.select_next_some() => match event {
                SwarmEvent::NewListenAddr { address, .. } => {
                    eprintln!("[PROTOCOL] Listening on {:?}", address);
                }
                SwarmEvent::Behaviour(MyBehaviourEvent::Mdns(mdns::Event::Discovered(list))) => {
                    for (peer_id, addr) in list {
                        let mut p = state.peers.lock().unwrap();
                        *p += 1;
                        eprintln!("[MESH] Discovered peer {} at {:?}", peer_id, addr);
                        swarm.behaviour_mut().kad.add_address(&peer_id, addr);
                        // Add direct route to this newly discovered peer
                        {
                            let mut table = dv_table.lock().unwrap();
                            table.add_direct_route(peer_id.to_string().as_str(), 1);
                            let count = table.route_count();
                            if count.is_multiple_of(5) { eprintln!("[ROUTE] Routing table size: {}", count); }
                        }
                        {
                            let mut eng = routing_engine.lock().unwrap();
                            // Neutral prior: matches the 0.5 default used by
                            // route_packet/best_neutrality_peer for unknown peers.
                            eng.update_neutrality(peer_id.to_string(), 0.5);
                        }
                    }
                }
                SwarmEvent::Behaviour(MyBehaviourEvent::Kad(kad::Event::OutboundQueryProgressed { result: kad::QueryResult::GetRecord(Ok(kad::GetRecordOk::FoundRecord(record))), .. })) => {
                    let key = String::from_utf8_lossy(record.record.key.as_ref()).to_string();
                    let value = String::from_utf8_lossy(&record.record.value).to_string();
                    eprintln!("[PROTOCOL] Found DHT Record: {} = {}", key, value);
                    if key.starts_with("job:") {
                        let mut jobs = state.jobs.lock().unwrap();
                        jobs.insert(key, value);
                    }
                }
                SwarmEvent::Behaviour(MyBehaviourEvent::Kad(event)) => {
                    eprintln!("[PROTOCOL] Kademlia Event: {:?}", event);
                }
                
                // --- Statement exchange via Gossipsub ---
                SwarmEvent::Behaviour(MyBehaviourEvent::Gossipsub(gossipsub::Event::Message { propagation_source: peer_id, message_id: _id, message })) => {
                    let topic = message.topic.to_string();
                    if topic == "xrnet-route-update" {
                        if let Ok(update) = serde_json::from_slice::<RouteUpdate>(&message.data) {
                            // Process route update via distance-vector engine
                            let changed = {
                                let mut table = dv_table.lock().unwrap();
                                table.process_update(&update, &peer_id.to_string())
                            };
                            if changed {
                                eprintln!("[ROUTE/UPDATE] Adopted new routes from {} (seq={})", peer_id, update.sequence_number);
                                // Force immediate re-advertisement to propagate change quickly
                                let (seq_now, entries) = {
                                    let mut table = dv_table.lock().unwrap();
                                    let s = table.next_sequence();
                                    let e = table.advertisement_entries();
                                    (s, e)
                                };
                                let update_reply = RouteUpdate { source_peer: local_peer_id.to_string(), sequence_number: seq_now, entries };
                                let update_topic = gossipsub::IdentTopic::new("xrnet-route-update");

                                if let Ok(data) = serde_json::to_vec(&update_reply) {
                                    swarm.behaviour_mut().gossipsub.publish(update_topic, data).ok();
                                }
                            }
                        }
                    } else if topic == "xrnet-routing" {
                        if let Ok(mut packet) = serde_json::from_slice::<MeshPacket>(&message.data) {
                            let my_id = local_peer_id.to_string();
                            
                            // Decision based on packet destiny:
                            if packet.at_destination(&my_id) {
                                eprintln!("[ROUTE/DELIVER] Packet arrived to destination {} from {} (hops={}/{} bytes={})", 
                                    packet.destination, packet.source, packet.hop_count, packet.max_hops, packet.payload.len());
                            } else if packet.next_hop == my_id && !packet.is_expired() {
                                let available: Vec<String> = swarm.connected_peers().map(|p| p.to_string()).collect();
                                let chosen_next = {
                                    let eng = routing_engine.lock().unwrap();
                                    let table = dv_table.lock().unwrap();
                                    eng.route_packet(&packet, available, &table)
                                };
                                if let Some(chosen_next) = chosen_next {
                                    packet.advance(chosen_next);
                                    if let Ok(forward_data) = serde_json::to_vec(&packet) {
                                        let rt = gossipsub::IdentTopic::new("xrnet-routing");
                                        if let Err(e) = swarm.behaviour_mut().gossipsub.publish(rt, forward_data) {
                                            eprintln!("[ROUTE/FWD] Forwarding publish error: {:?}", e);
                                        } else {
                                            eprintln!("[ROUTE/FWD] Forwarded packet from {} to {} (dest={}) [hop {}/{}]", 
                                                packet.source, packet.next_hop, packet.destination, packet.hop_count, packet.max_hops);
                                        }
                                    }
                                }
                            } else {
                                // Packet is not for us right now; discard based on topic dedup or silence errors
                                // println!("[ROUTE/SKIP] Packet not for us right now: dest={} next_hop={} local={}", packet.destination, packet.next_hop, my_id);
                            }
                        }
                    } else if topic == "spatial_sync" {
                        // Receive path for BroadcastSpatialUpdate: store peer splats for get_all_splats.
                        if let Ok(update) = serde_json::from_slice::<crate::spatial::SpatialUpdate>(&message.data) {
                            let mut mgr = state.spatial_manager.lock().unwrap();
                            mgr.receive_network_update(update);
                        }
                    } else {
                        eprintln!("[PROTOCOL] Got gossipsub message on topic: {} (len={})", topic, message.data.len());
                    }
                }
                _ => {}
            }
        }
    }
}
