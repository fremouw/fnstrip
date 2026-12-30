//! Esc and the F-keys are down for as long as a finger is on them, if the service can do that.

use super::*;

const ESC: u32 = 60;
const F12: u32 = 2_100;
/// Between them, on the controls row's sliders and the F-keys.
const MIDDLE: u32 = 1_100;

struct Bar {
    session: RendererSession,
    connection: HardwareConnection,
    service: OwnedFd,
    ms: u64,
}

impl Bar {
    fn new(holds: bool) -> Self {
        let mut session = RendererSession::new(
            DisplayDimensions::new(2_170, 60).expect("bar size"),
            RequestIds { next: 2 },
            StockCapabilities::DISPLAY_BRIGHTNESS | StockCapabilities::AUDIO,
        )
        .expect("session");
        session.input.keys.holds = holds;
        let (connection, service) = t1_platform::seqpacket::pair_for_test().expect("socket pair");
        Self {
            session,
            connection: HardwareConnection::new(connection),
            service,
            ms: 1_000,
        }
    }

    /// The fingers on the bar, as `(id, x)`, 100 ms after the last change; returns what the
    /// service is asked for.
    fn touch(&mut self, fn_pressed: bool, fingers: &[(u8, u32)]) -> Vec<ClientMessage> {
        self.ms += 100;
        self.session.now = Duration::from_millis(self.ms);
        let contacts = fingers.iter().map(|(id, x)| contact(*id, *x, 30)).collect();
        let frame = raw_input(self.ms * 1_000_000, fn_pressed, contacts);
        self.session
            .handle(
                Envelope {
                    request_id: 0,
                    message: ServiceMessage::InputFrame(frame),
                },
                &self.connection,
            )
            .expect("input");
        self.asked()
    }

    fn asked(&mut self) -> Vec<ClientMessage> {
        let mut asked = Vec::new();
        let mut buffer = vec![0; MAX_PACKET_LENGTH];
        while let Ok((length, _)) =
            SeqPacketClient::new(self.service.as_fd()).receive_at_most_one_fd(&mut buffer)
        {
            let envelope = wire::decode_client(
                &buffer[..length],
                AncillaryMetadata::default(),
                Some(self.session.dimensions),
            )
            .expect("a valid request");
            asked.push(envelope.message);
        }
        asked
    }
}

fn down(key: KeyCode) -> ClientMessage {
    ClientMessage::SetKey(SetKey { key, pressed: true })
}

fn up(key: KeyCode) -> ClientMessage {
    ClientMessage::SetKey(SetKey {
        key,
        pressed: false,
    })
}

#[test]
fn esc_is_down_while_the_finger_is() {
    let mut bar = Bar::new(true);
    assert_eq!(bar.touch(false, &[(1, ESC)]), [down(KeyCode::Escape)]);
    assert!(bar.touch(false, &[(1, ESC)]).is_empty());
    // Only the lift counts, wherever the finger went.
    assert!(bar.touch(false, &[(1, MIDDLE)]).is_empty());
    assert_eq!(bar.touch(false, &[]), [up(KeyCode::Escape)]);
    assert!(bar.touch(false, &[]).is_empty());
}

#[test]
fn an_f_key_stays_down_when_fn_goes_up_first() {
    let mut bar = Bar::new(true);
    assert!(bar.touch(true, &[]).is_empty());
    assert_eq!(bar.touch(true, &[(1, F12)]), [down(KeyCode::F12)]);
    assert!(bar.touch(false, &[(1, F12)]).is_empty());
    // Nor does the finger press what the controls row has there.
    assert_eq!(bar.touch(false, &[]), [up(KeyCode::F12)]);
}

#[test]
fn two_fingers_hold_two_keys() {
    let mut bar = Bar::new(true);
    bar.touch(true, &[]);
    assert_eq!(bar.touch(true, &[(1, ESC)]), [down(KeyCode::Escape)]);
    let both = [(1, ESC), (2, F12)];
    assert_eq!(bar.touch(true, &both), [down(KeyCode::F12)]);
    assert_eq!(bar.touch(true, &[(2, F12)]), [up(KeyCode::Escape)]);
    assert_eq!(bar.touch(true, &[]), [up(KeyCode::F12)]);
}

#[test]
fn two_fingers_on_one_key_are_one_press() {
    let mut bar = Bar::new(true);
    assert_eq!(bar.touch(false, &[(1, ESC)]), [down(KeyCode::Escape)]);
    let both = [(1, ESC), (2, ESC + 10)];
    assert!(bar.touch(false, &both).is_empty());
    assert!(bar.touch(false, &[(2, ESC + 10)]).is_empty());
    assert_eq!(bar.touch(false, &[]), [up(KeyCode::Escape)]);
}

#[test]
fn what_ends_a_touch_lets_its_key_go() {
    let ends: [fn(&mut RendererSession); 3] = [
        |session| session.set_locked(true),
        |session| session.input.cancel_touches(),
        |session| {
            session.dark_with_screen = true;
            session.provider_off = Some(true);
            session.follow_screen();
        },
    ];
    for end in ends {
        let mut bar = Bar::new(true);
        assert_eq!(bar.touch(false, &[(1, ESC)]), [down(KeyCode::Escape)]);
        end(&mut bar.session);
        bar.session.send_key_changes(&bar.connection).expect("sent");
        assert_eq!(bar.asked(), [up(KeyCode::Escape)]);
        // The finger still there doesn't press it again.
        assert!(bar.touch(false, &[(1, ESC)]).is_empty());
        assert!(bar.touch(false, &[]).is_empty());
    }
}

#[test]
fn an_older_service_gets_a_tap_as_the_finger_lifts() {
    let mut bar = Bar::new(false);
    assert!(bar.touch(false, &[(1, ESC)]).is_empty());
    assert_eq!(
        bar.touch(false, &[]),
        [ClientMessage::TapKeys(TapKeys {
            keys: vec![KeyCode::Escape]
        })]
    );
}
