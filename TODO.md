# TODO: xrnet Granular Tasks

## Phase 6: Deep Economic & App Ecosystem
- [x] Implement multi-hop packet forwarding and routing algorithm.
- [x] Expose distance-vector routing table and multi-hop dispatch API (`/api/routing/routes`, `/api/routing/dispatch`) and interactive dashboard UI.
- [x] Expand ZK-Matchmaking to support privacy-preserving social compatibility.
- [x] Integrate dynamic compatibility scoring and Groth16 verification into SocialMatchPanel UI.
- [x] Design plugin architecture for third-party mesh-managed applications (Wasm sandbox).
- [ ] Research homomorphic encryption for advanced social matchmaking.
- [x] Connect Neutral Arbitration logic to Escrow dispute resolution flow.

## Maintenance & Monitoring
- [ ] Replace `println!` in request handlers with a proper logger (panics if stdout breaks, e.g. broken pipe — observed 2026-12-22: Start-Job instance with dead stdout pipe closed PUT/shutdown connections; file-logged instance healthy).
- [x] Verify Tier-1/Tier-2 file-only changes at runtime (verified live 2026-12-21): `cargo test` 18+1 passed; `tsc`/vite build exit 0 (32 modules); backend boot + live `GET /api/status|telemetry|routing|jobs|messages|spatial|plugins|profile` all 200; `GET /api/dht/get/profile:qa-audit-test` roundtrip OK; messages send→recent roundtrip OK; spatial upload→splats roundtrip OK; escrow create→fund OK with honest dispute/resolve failures (single-node, no arbitrator); Bobcoin proxy honest 404. Remaining from that batch: Edge listener crawl + Muse.ai sweep (no CDP command channel / no project thread).
- [x] Verify escrow guard pass live (verified live 2026-12-22, backend PID 82584): create→fund `success:true`; dispute on arbitrator-less single node honestly returns `No neutral arbitrator available`; safe-JSON + `res.ok` guards in all 5 `EscrowPanel.tsx` handlers report unreachable vs rejected without fabricated success.
- [x] Verify honest-failure pass live (verified live 2026-12-22, backend PID 82584): status/telemetry/routing/jobs/messages/spatial/plugins/profile all 200; DHT PUT→GET roundtrip OK, DHT miss returns explicit `not_found`; messages send→recent roundtrip OK; spatial correct-shape upload→splats count=1 (earlier 422 was probe-shape error, not a backend defect); social match returns score + matches; dispatch succeeds via neutrality fallback; Bobcoin honestly returns `Not Found` with no consensus node. Zero bare `.json()` callers remain.
- [ ] Monitor production mesh stability via Mesh Fleet Monitor.
- [ ] Execute periodic benchmark load tests on target hardware.
- [ ] Refine Kademlia DHT replication factors for high-scale data.
- [x] Fix dead code warnings in routing and mesh components.

## Optimization
- [x] Refactor monolithic backend src/main.rs into discrete Axum route modules.
- [x] Modularize React App.tsx into separate component files.

---
*Last updated: 2026-12-20*
*Note: autonomous `Protocol Analysis <timestamp>` appendage removed this pass (was lines 26-246+, empty headers, no task content); recoverable via git history.*
