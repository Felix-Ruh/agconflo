//! Waiting for a person's answer on standard input, read on a thread of its
//! own, or for a signal that stops the run, caught only while it waits.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender};

use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};

/// The signals that stop a run waiting for an answer on standard input.
// @The signals that stop a run waiting for an answer,IMPL_ASKING_STOPPING,impl,[CREQ_COMMAND_LETS_THE_RUN_GO_ON_A_SIGNAL],[DEC_SIGNALS_THAT_STOP_AN_ASKING_RUN]
pub const STOPPING: [i32; 3] = [SIGINT, SIGTERM, SIGHUP];

/// What standard input gave for one answer.
pub enum Given {
    /// The answer.
    Answer(String),
    /// The input ended, or could not be read for the reason given, before the
    /// line ending the answer; `part` when some of the answer had been read.
    Ended { part: bool, why: Option<String> },
}

/// What reached the thread waiting for an answer.
enum Event {
    /// What standard input gave.
    Given(Given),
    /// A signal of [`STOPPING`], by its number.
    Signal(i32),
}

/// Where a run asking on standard input waits: the channel its answers and
/// the signals of [`STOPPING`] arrive on, the switch giving those signals
/// their default action, and the last of them a handler caught.
pub struct Waiting {
    sender: Sender<Event>,
    events: Receiver<Event>,
    outside: Arc<AtomicBool>,
    caught: Arc<AtomicUsize>,
}

impl Waiting {
    /// Each signal of [`STOPPING`] registered: its number kept first, then its
    /// default action taken while the run does not wait, then the signal sent
    /// to the channel; or why one could not be registered.
    // @A stopping signal caught while the run waits and its default kept elsewhere,IMPL_ASKING_WAITING,impl,[CREQ_COMMAND_LETS_THE_RUN_GO_ON_A_SIGNAL, CREQ_COMMAND_SIGNAL_DURING_A_STEP_AS_BEFORE],[DEC_SIGNALS_THROUGH_SIGNAL_HOOK]
    pub fn registered() -> std::io::Result<Self> {
        let waiting = Self::unregistered();
        for signal in STOPPING {
            let number = usize::try_from(signal).unwrap_or_default();
            signal_hook::flag::register_usize(signal, Arc::clone(&waiting.caught), number)?;
            signal_hook::flag::register_conditional_default(signal, Arc::clone(&waiting.outside))?;
        }
        let mut signals = signal_hook::iterator::Signals::new(STOPPING)?;
        let sender = waiting.sender.clone();
        std::thread::spawn(move || {
            for signal in signals.forever() {
                let _ = sender.send(Event::Signal(signal));
            }
        });
        Ok(waiting)
    }

    /// A [`Waiting`] no signal reaches, its signals' default action on.
    fn unregistered() -> Self {
        let (sender, events) = std::sync::mpsc::channel();
        Self {
            sender,
            events,
            outside: Arc::new(AtomicBool::new(true)),
            caught: Arc::new(AtomicUsize::new(0)),
        }
    }

    /// One answer as `read` gives it on a thread of its own, `ask` called once
    /// the signals stop taking their default action, taken again once it comes;
    /// or the signal that came first or meanwhile, their default left off.
    // @An answer or a stopping signal waited for and the signal seen however close they come,IMPL_ASKING_WAIT,impl,[CREQ_COMMAND_LETS_THE_RUN_GO_ON_A_SIGNAL],[DEC_SIGNALS_THROUGH_SIGNAL_HOOK]
    pub fn answer(
        &self,
        ask: impl FnOnce(),
        read: impl FnOnce() -> Given + Send + 'static,
    ) -> Result<Given, i32> {
        self.outside.store(false, Ordering::SeqCst);
        ask();
        let sender = self.sender.clone();
        std::thread::spawn(move || {
            let _ = sender.send(Event::Given(read()));
        });
        let given = match self.events.recv() {
            Ok(Event::Signal(signal)) => return Err(signal),
            Ok(Event::Given(given)) => given,
            Err(_) => Given::Ended {
                part: false,
                why: Some("nothing is left to read it".to_owned()),
            },
        };
        self.outside.store(true, Ordering::SeqCst);
        match self.caught.load(Ordering::SeqCst) {
            0 => Ok(given),
            caught => {
                self.outside.store(false, Ordering::SeqCst);
                Err(i32::try_from(caught).unwrap_or(SIGTERM))
            }
        }
    }
}

// --- tests -------------------------------------------------------------------
// Bare functions named after their test cases.

#[cfg(test)]
#[test]
fn signal_beside_an_answer_stops_the_run() {
    // A signal caught while the answer was read stops the run, the answer
    // having come first, and the default stays off for the removal.
    let waiting = Waiting::unregistered();
    let caught = Arc::clone(&waiting.caught);
    let got = waiting.answer(
        || caught.store(2, Ordering::SeqCst),
        || Given::Answer("ok\n".to_owned()),
    );
    assert!(matches!(got, Err(2)));
    assert!(!waiting.outside.load(Ordering::SeqCst));

    // A signal sent before the answer comes stops it the same way.
    let waiting = Waiting::unregistered();
    let sender = waiting.sender.clone();
    let got = waiting.answer(
        move || {
            let _ = sender.send(Event::Signal(15));
        },
        || {
            std::thread::sleep(std::time::Duration::from_millis(200));
            Given::Answer("late\n".to_owned())
        },
    );
    assert!(matches!(got, Err(15)));
    assert!(!waiting.outside.load(Ordering::SeqCst));

    // The control: no signal, the answer, the default off while it was asked
    // and on again once it came.
    let waiting = Waiting::unregistered();
    let outside = Arc::clone(&waiting.outside);
    let mut asked_outside = None;
    let got = waiting.answer(
        || asked_outside = Some(outside.load(Ordering::SeqCst)),
        || Given::Answer("ok\n".to_owned()),
    );
    assert!(matches!(got, Ok(Given::Answer(answer)) if answer == "ok\n"));
    assert_eq!(asked_outside, Some(false));
    assert!(waiting.outside.load(Ordering::SeqCst));
}
