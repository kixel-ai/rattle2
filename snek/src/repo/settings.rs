use snek::Digest;
use snek::manifest::Manifest;

/// What the manifests say that decides a program's MIR and answers, and nothing of the rest.
pub(crate) fn settings(
    manifest: &Manifest,
    chain: &[String],
    folder: &str,
    stdlib: Digest,
) -> Digest {
    // Not the bundle of any host, which is in the keys of its steps. So each host writes the same, and a new bundle of the same
    // library makes no MIR stale.
    let mut parts = vec![manifest.root().rattle.commit.clone(), stdlib.to_string()];
    let module = |it: &str| {
        if it.starts_with("external/") {
            it.to_owned()
        } else {
            snek::manifest::normalize_name(it).unwrap_or_else(|_| it.to_owned())
        }
    };
    for it in chain {
        parts.push(module(it));
        if it == folder {
            parts.push(
                chain
                    .iter()
                    .map(|it| module(it))
                    .collect::<Vec<_>>()
                    .join(" "),
            );
        } else {
            parts.push(
                manifest
                    .library_declared(it)
                    .unwrap_or_default()
                    .iter()
                    .map(|it| module(it))
                    .collect::<Vec<_>>()
                    .join(" "),
            );
        }
        parts.extend(manifest.outside(it).map(|it| it.from.place()));
        // No crate can have either name. That of another repository is in the hash of its own `snek.toml`, which only a host that gets
        // that repository can read.
        if manifest.outside(it).is_none() && manifest.is_model_only(it) {
            parts.push("model-only".to_owned());
        }
    }
    for (of, module) in manifest.rs(folder).iter().flat_map(|it| &it.stand_ins) {
        parts.push(format!("stand-in {of}={module}"));
    }
    if let Some(it) = manifest.wanted(folder) {
        parts.extend([&it.exports, &it.interpreted, &it.shown].map(|it| it.join(" ")));
        parts.extend(it.calls);
    }
    Digest::of_parts(parts.iter().map(|it| it.as_bytes()))
}
