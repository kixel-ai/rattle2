//! How a reader goes on where the port answers otherwise than moq does, on purpose. `parity/origin/moq-net/resume.rs` leaves these steps
//! out of the scripts that it compares, so only Rattle's interpreter and these tests have them.

/// Runs steps such as `serve 0 0`, each with a source and a group, and gives what the last ones said. That is without what the source
/// that serves is still asked for, but for the groups in `asked`.
fn said(steps: &str, asked: &[u8]) -> Vec<String> {
    let mut script = vec![64];
    let mut count = 0;
    for step in steps.split(", ") {
        let parts: Vec<_> = step.split(' ').collect();
        let [name, source, group] = parts[..] else {
            panic!("{step} hasn't three parts");
        };
        let op = match name {
            "serve" => 0,
            "write" => 2,
            "cut" => 9,
            "drop" => 10,
            "gone" => 13,
            "finish" => 15,
            _ => panic!("no step is {name}"),
        };
        let source: u8 = source.parse().expect("a source");
        script.extend([op + 16 * source, group.parse().expect("a group")]);
        count += 1;
    }
    let text = String::from_utf8(moq_origin::answer(&script).bytes().to_vec()).expect("text");
    let lines: Vec<_> = text
        .lines()
        .map(|line| {
            let (news, asks) = line.split_at(line.find("asks ").unwrap_or(line.len()));
            let asks = asks.split("asks ").map(str::trim);
            let asks = asks.filter(|it| it.parse().is_ok_and(|it| asked.contains(&it)));
            let mut line = news.trim().to_string();
            for key in asks {
                line.push_str(&format!(" asks {key}"));
            }
            line.trim().to_string()
        })
        .collect();
    assert_eq!(lines.len(), count, "{text}");
    lines
}

fn last(steps: &str, asked: &[u8]) -> String {
    said(steps, asked).pop().expect("a step")
}

#[test]
fn a_group_goes_on_from_its_source_if_the_next_route_lacks_it() {
    let begun = "serve 0 0, write 0 7, write 0 3, serve 1 0, drop 1 3";
    assert_eq!(last(begun, &[3]), "", "the reader isn't cut off");
    assert_eq!(
        last(&format!("{begun}, write 0 3"), &[3]),
        "group 3 has 2 whole"
    );
    assert_eq!(
        last(&format!("{begun}, cut 0 3"), &[3]),
        "group 3 has 1 cut",
        "none is left that has it"
    );
}

#[test]
fn one_source_writes_a_group_until_the_route_has_it() {
    let both = "serve 0 0, write 0 4, write 0 7, serve 1 0, write 0 4, write 1 4";
    let lines = said(both, &[4]);
    assert_eq!(
        lines[4], "group 4 has 2 asks 4",
        "the one before still writes"
    );
    assert_eq!(lines[5], "group 4 has 3", "and the route takes it over");
    assert_eq!(last(&format!("{both}, write 0 4"), &[4]), "");
    assert_eq!(
        last(&format!("{both}, write 0 4, write 1 4"), &[4]),
        "group 4 has 4 whole"
    );
}

#[test]
fn a_source_before_brings_nothing_from_the_boundary_on() {
    let begun = "serve 0 0, write 0 4, serve 1 0";
    assert_eq!(last(&format!("{begun}, write 0 6"), &[6]), "asks 6");
    assert_eq!(
        last(&format!("{begun}, write 0 3"), &[3]),
        "group 3 has 1 asks 3"
    );
}

#[test]
fn a_cut_of_a_source_before_isnt_charged_to_the_route() {
    let cut = "serve 0 0, write 0 7, write 0 4, serve 1 0, cut 0 4, write 1 4, cut 1 4";
    assert_eq!(last(cut, &[4]), "asks 4", "the first of its two");
    let twice = format!("{cut}, write 1 4, cut 1 4");
    assert_eq!(last(&twice, &[4]), "group 4 has 3 cut");
}

#[test]
fn a_group_waits_for_the_next_route_however_often_it_was_cut() {
    let cut = "serve 0 0, write 0 7, write 0 4, cut 0 4, gone 0 0";
    assert_eq!(last(cut, &[4]), "");
    let next = format!("{cut}, serve 1 0, write 1 4, cut 1 4");
    assert_eq!(last(&next, &[4]), "asks 4");
}

#[test]
fn the_end_waits_for_what_a_source_before_still_owes() {
    let mut steps = "serve 0 0, write 0 7, serve 1 0, drop 1 0, finish 0 0".to_string();
    for (group, frames) in [(1, 3), (2, 5), (3, 2), (4, 4), (5, 1), (6, 3), (7, 4)] {
        for _ in 0..frames {
            steps.push_str(&format!(", write 1 {group}"));
        }
    }
    assert_eq!(last(&steps, &[0]), "group 7 has 5 whole", "but not over");
    assert_eq!(
        last(&format!("{steps}, write 0 0"), &[0]),
        "group 0 has 1 whole over"
    );
    assert_eq!(last(&format!("{steps}, drop 0 0"), &[0]), "over");
}
