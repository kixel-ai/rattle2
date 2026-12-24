//! Compares the translation with the answers of kixel-net and moq-net, which `just record moq_route` wrote.

const RECORDED: &str = include_str!("../../../rattle/moq_route/moq.txt");

#[test]
fn real_routes_agree() {
    let mut lines: Vec<&str> = RECORDED.lines().collect();
    // Miri would take hours for all, so it takes the shortest of each.
    if cfg!(miri) {
        lines.sort_by_key(|it| (it.split(' ').next(), it.len()));
        lines.dedup_by_key(|it| it.split(' ').next());
    }
    assert!(lines.len() >= if cfg!(miri) { 5 } else { 600 });
    for line in lines {
        let [name, hex, answer] = line.split(' ').collect::<Vec<_>>()[..] else {
            panic!("three parts: {line}")
        };
        // A block of its own, so that a sanitizer sees a read past the end.
        let script: Box<[u8]> = (0..hex.len() / 2)
            .map(|it| u8::from_str_radix(&hex[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        let function = match name {
            "mesh" => moq_route::mesh_cases,
            "hub" => moq_route::hub_cases,
            "drain" => moq_route::drain_cases,
            "tree" => moq_route::tree_cases,
            "moved" => moq_route::moved_cases,
            other => panic!("{other} is new"),
        };
        assert_eq!(function(&script).to_string(), answer, "{line}");
    }
}

/// A mesh's trace ends with whether each of its routers stopped restating claims for want of changes, and not of turns,
/// which nothing proves: `Router::is_settled`.
#[test]
fn routers_settle() {
    for line in RECORDED.lines().step_by(if cfg!(miri) { 50 } else { 1 }) {
        let Some(hex) = line
            .strip_prefix("mesh ")
            .and_then(|it| it.split(' ').next())
        else {
            continue;
        };
        let script: Vec<u8> = (0..hex.len() / 2)
            .map(|it| u8::from_str_radix(&hex[2 * it..2 * it + 2], 16).expect("hexadecimal"))
            .collect();
        let routers = usize::from(script[0] % 4 + 1);
        let trace = moq_route::mesh(&script);
        let settled = &trace.bytes()[trace.bytes().len() - routers..];
        assert!(settled.iter().all(|it| *it == 1), "{line}");
    }
}
