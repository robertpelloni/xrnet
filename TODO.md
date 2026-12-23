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
- [x] Pin `frontend/src/config.ts` API host to `http://127.0.0.1:3000` (was `localhost`, which resolves to `::1` where a foreign app answers without CORS headers — Edge CDP audit caught live CORS failures on every panel fetch; re-audit after fix: 178 events, 0 serious, bundle `index-BH6L7Euk.js`; this loop rebuilt to `index-B5cKKRLP.js` after the neutrality-label edit and re-verified live in Edge: in-page fetch `ok:true`, zero console/network errors).
- [x] Verify Tier-1/Tier-2 file-only changes at runtime (verified live 2026-12-21): `cargo test` 18+1 passed; `tsc`/vite build exit 0 (32 modules); backend boot + live `GET /api/status|telemetry|routing|jobs|messages|spatial|plugins|profile` all 200; `GET /api/dht/get/profile:qa-audit-test` roundtrip OK; messages send→recent roundtrip OK; spatial upload→splats roundtrip OK; escrow create→fund OK with honest dispute/resolve failures (single-node, no arbitrator); Bobcoin proxy honest 404. Remaining from that batch: Edge listener crawl + Muse.ai sweep (no CDP command channel / no project thread).
- [x] Verify escrow guard pass live (verified live 2026-12-22, backend PID 82584): create→fund `success:true`; dispute on arbitrator-less single node honestly returns `No neutral arbitrator available`; safe-JSON + `res.ok` guards in all 5 `EscrowPanel.tsx` handlers report unreachable vs rejected without fabricated success.
- [x] Verify honest-failure pass live (verified live 2026-12-22, backend PID 82584): status/telemetry/routing/jobs/messages/spatial/plugins/profile all 200; DHT PUT→GET roundtrip OK, DHT miss returns explicit `not_found`; messages send→recent roundtrip OK; spatial correct-shape upload→splats count=1 (earlier 422 was probe-shape error, not a backend defect); social match returns score + matches; dispatch succeeds via neutrality fallback; Bobcoin honestly returns `Not Found` with no consensus node. Zero bare `.json()` callers remain.
- [ ] Monitor production mesh stability via Mesh Fleet Monitor.
- [ ] Execute periodic benchmark load tests on target hardware.
- [ ] Refine Kademlia DHT replication factors for high-scale data.
- [x] Fix dead code warnings in routing and mesh components.

## File-only pass 2026-12-22 (verified LIVE 2026-12-22 this loop: cargo 20+1 passed, vite build exit 0, backend boot + full route/write roundtrips OK, Edge real-browser audit clean)
- [x] Neutrality label honesty: `MonitoringDashboard.tsx` Global Neutrality Index label said `(Sim)` + "fixed backend placeholder" — STALE after computed-neutrality fix. APPLIED 2026-12-22, VERIFIED LIVE this loop: Edge audit tab rendered `Global Neutrality Index: 93.3%` (computed mean after `register_metric qa-peer`, no `(Sim)` label); in-page `fetch /api/status` → `neutrality 0.933…`, `best_arbitrator qa-peer`.
- [x] ZK verifier honesty: `backend/src/social.rs::verify_zk_match` always-true stub now carries an explicit NOTE comment (open P2/Tier-3, homomorphic research still in TODO) — APPLIED 2026-12-22 (read-back verified, runtime UNVERIFIED).
- [x] Stdout-hardening: `println!` in API handlers (`dht.rs`, `governance.rs`, `system.rs` shutdown/feedback/protocol/security) → `eprintln!` — APPLIED 2026-12-22 (read-back verified, runtime UNVERIFIED). Proper logger (tracing) still open; `mesh.rs`/`main.rs` informational prints left untouched.
- [x] Stdout-hardening extension 2026-12-23: `println!` → `eprintln!` in `backend/src/mesh.rs` (15 sites) + `backend/src/main.rs` startup line — APPLIED (read-back verified, runtime UNVERIFIED — shell down, no `cargo test`/build/boot). Only commented `ROUTE/SKIP` line remains. Full `tracing` logger still open.

## File-only gap audit 2026-12-22 (verified via search/read_file, runtime UNVERIFIED — shell down, no cargo/tsc/boot)
- [x] Route-vs-UI reconciliation: 28 functional backend routes + 2 doc lines across 11 `api` modules; frontend `fetch` callers in `frontend/src` cover all 28 (`bobcoin` 2, `dht` 3, `escrow` 5, `governance` 1, `jobs` 1, `messages` 2, `plugin` 4, `routing` 2, `social` 1, `spatial` 2, `system` 5). Only orphan is `/api/peers/connect` (no backend route — `DiscoveryPanel.tsx` honestly reports unsupported, by design). Zero bare `.json()` callers (all use `.catch(() => null)`); `res.ok` guards present across App + all 12 panels; `title` tooltips present across App + all 12 panels.
- [x] Replace hardcoded `neutrality = 1.0` in `backend/src/api/system.rs` (telemetry + status) with computed index — APPLIED 2026-12-22 (read-back verified, runtime UNVERIFIED): both handlers now report the mean `NeutralArbitrator::calculate_score` across registered peers, defaulting to `1.0` on an empty table so single-node output is unchanged.
- [x] Replace hardcoded `"zk_verified": true` in `backend/src/api/social.rs:65` with the actual `verify_zk_match` outcome per match — APPLIED 2026-12-22 (read-back verified, runtime UNVERIFIED): flag is now `verified_matches.len() == matches.len()`; identical output under the current always-true verifier, truthful once verification is real. Deeper stub `verify_zk_match` always-true (`social.rs:97-103`) remains open P2.
- [x] Decide stake in `NeutralityMetric` (`backend/src/governance.rs:4-10` has no stake field) — DECIDED 2026-12-22: no stake field by design (design-note comment on the struct); `GovernancePanel` stake stays display-only until a staking model is specified.
- [x] Replace mesh initial `update_neutrality(.., 0.9)` supposition (`backend/src/mesh.rs:160`) and `local_mesh_loopback` dispatch fallback (`backend/src/api/routing.rs:109`) — APPLIED 2026-12-22 (read-back verified, runtime UNVERIFIED): new-peer prior is now neutral `0.5` (matches the `unwrap_or(&0.5)` default in `route_packet`/`best_neutrality_peer`); loopback fallback value kept (UI + prior verified runs depend on it) but the dispatch message now honestly reports the loopback instead of claiming a remote dispatch.
- [x] Live-verify current tree after shell recovery (verified live 2026-12-22, escalated shell): `cargo test` 20 unit + 1 integration passed; `tsc`/vite build exit 0 (32 modules); backend boot + full route/write roundtrips OK (DHT PUT→GET + explicit `not_found`; messages send→recent; spatial correct-shape upload→splats count=1; social match; escrow create→fund `success:true` + honest arbitrator-less dispute failure; plugin register→list→exec→delete→empty; dispatch honest loopback; Bobcoin honest `Not Found`; governance register → computed neutrality `0.933…` live on status+telemetry; graceful shutdown `shutting_down` + port freed; preview `:4173` HTTP 200 then stopped by verified PID). Remaining: Edge browser-listener crawl (needs dedicated audit tab) + Muse.ai sweep (no verified project thread) — then commit (stays `0.1.164`).

## Optimization
- [x] Refactor monolithic backend src/main.rs into discrete Axum route modules.
- [x] Modularize React App.tsx into separate component files.

## Loop 2026-12-23 live-verification pass (verified live this loop via escalated shell + isolated Edge CDP)
- [x] Live-verify current tree after shell recovery: `cargo test` 20+1 passed; vite build exit 0 (32 modules, `index-B5cKKRLP.js`); file-logged backend boot + full route/write roundtrips OK (DHT PUT→GET, messages send→recent, governance register → computed neutrality `0.962` live on status+telemetry, spatial correct-shape upload→splats count=1, social match score 0.333, escrow create→fund `success:true`, plugin register→list→delete→empty, Bobcoin honest `Not Found`); Edge isolated audit tab clean (title `frontend`, h1 `xrnet`, 29 buttons, in-page fetch `ok:true` neutrality `0.962`, 0 console/network errors); graceful shutdown + `:3000`/`:4173` freed, audit tab closed. Stdout-hardening extension (`main.rs` + `mesh.rs` `println!`→`eprintln!`) confirmed at runtime — no new gaps.
- [ ] Unblock Muse.ai sweep + multi-model consensus: needs verified project thread handle (none in reachable CDP slice; base page only) — advisory only, Robert decides.
- [ ] Keep Tier-3 warm without starvation: federation bridging, homomorphic-encryption research, Wasm hardening (no box flips without runtime).

---
*Last updated: 2026-12-20*
*Note: autonomous `Protocol Analysis <timestamp>` appendage removed this pass (was lines 26-246+, empty headers, no task content); recoverable via git history.*
