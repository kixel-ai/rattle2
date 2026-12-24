//! The port on each text that moq-webrtc's own tests rewrite: both have to write the same.

use moq_webrtc_port as port;

use super::*;

pub(super) fn whole(sdp: &str) -> String {
    let real = super::whole_alone(sdp);
    assert_eq!(port::whole(sdp), real);
    real
}

/// After the port, because the real one only gives what str0m read.
pub(crate) fn parse_offer(body: &str, lines: Lines) -> Result<Offer> {
    let twin = port::Offer::parse(body, matches!(lines, Lines::Every));
    let real = super::parse_offer_alone(body, lines);
    match (&real, twin) {
        (Ok(real), Ok(twin)) => {
            assert_eq!(real.password.as_deref(), twin.password());
            assert_eq!(real.sdp.media_lines.len(), twin.sections());
            // All that this has to say of the refused ones is where they go.
            for answer in [
                "",
                "m=audio 9 X 0\r\n",
                "m=audio 9 X 0\r\nm=video 0 X 0\r\n",
            ] {
                assert_eq!(
                    super::render(answer, &real.refused),
                    twin.render_answer(answer)
                );
            }
            let text = twin.text().unwrap_or(body);
            assert!(read_whole(text, twin.sections()).is_ok());
            TWINS.with(|it| it.borrow_mut().push((format!("{:?}", real.refused), twin)));
        }
        (Ok(_), Err(_)) => panic!("the port refuses an offer"),
        // Only str0m can refuse what the port takes.
        (Err(Error::InvalidSdp(why)), Ok(_)) => assert!(
            !why.contains("audio or video") && !why.contains(" has no "),
            "{why}"
        ),
        (Err(_), _) => {}
    }
    real
}

thread_local! {
    /// The offers that this thread's test read, by what was refused of each.
    static TWINS: std::cell::RefCell<Vec<(String, port::Offer)>> = const { std::cell::RefCell::new(Vec::new()) };
}

pub(super) fn render(answer: &str, refused: &Refused) -> String {
    let real = super::render_alone(answer, refused);
    let refused = format!("{refused:?}");
    TWINS.with(|it| {
        if let Some((_, twin)) = it.borrow().iter().find(|it| it.0 == refused) {
            assert_eq!(twin.render_answer(answer), real);
        }
    });
    real
}

pub(crate) fn cap_answer(answer: &str, rate: moq_net::bandwidth::Rate) -> String {
    let real = super::cap_answer_alone(answer, rate);
    assert_eq!(port::cap_answer(answer, rate.as_bps()), real);
    real
}
