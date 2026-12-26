//! Two connections and what is between them: that they go on together, over a network that `klaw` makes as bad as it may be, that they
//! work with a real TLS, that they use several paths, and where ours does something else than `kuic`.

mod differences;
#[cfg(all(not(debug_assertions), not(miri), target_pointer_width = "64"))]
mod model;
mod net;
mod paths;
#[cfg(all(not(miri), target_pointer_width = "64"))]
#[path = "../../../kuic_tls.rs"]
mod session;
#[cfg(all(not(miri), target_pointer_width = "64"))]
mod tls;
mod toy;
