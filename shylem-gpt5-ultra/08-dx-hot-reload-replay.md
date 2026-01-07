## DX: Hot Reload, Replay, Simulation

### Hot Reload
- Watcher triggers recompilation
- Runtime captures Snapshot + Journal cursor
- New code version mounts; Runtime restores state and resumes

### Replay/Time Travel
- Developer tools UI to scrub journal
- Deterministic re-run with injected time/rand

### Simulation
- Generate synthetic action sequences
- Fuzz UI by randomizing valid Actions under constraints for robustness testing



