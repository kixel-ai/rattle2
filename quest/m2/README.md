# Wait concurrency core and moq-net wire codecs

## Goal

Build and ship the pure native Rattle `Wait` poll-native concurrency core (with proven zero lost/spurious wakeups and linear `WokenTicket` consumption, no old `kio::Waiter` shim) and port `moq-net`'s bottom-up sans-IO wire codecs via `mir2rs`.
