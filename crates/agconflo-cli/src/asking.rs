//! Waiting for a person's answer on standard input, read on a thread of its
//! own, or for a signal that stops the run, caught only while it waits.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::RecvTimeoutError;
use std::time::Duration;

use signal_hook::consts::{SIGINT, SIGTERM};

/// The signals that stop a run waiting for an answer on standard input.
// @The signals that stop a run waiting for an answer,IMPL_ASKING_STOPPING,impl,[CREQ_COMMAND_LETS_THE_RUN_GO_ON_A_SIGNAL],[DEC_SIGNALS_THAT_STOP_AN_ASKING_RUN]
#[cfg(not(windows))]
pub const STOPPING: &[i32] = &[SIGINT, SIGTERM, signal_hook::consts::SIGHUP];

/// Those of them Windows has.
// @The signals that stop a run waiting for an answer on Windows,IMPL_ASKING_STOPPING_ON_WINDOWS,impl,[CREQ_COMMAND_LETS_THE_RUN_GO_ON_A_SIGNAL],[DEC_NO_HANGUP_ON_WINDOWS]
#[cfg(windows)]
pub const STOPPING: &[i32] = &[SIGINT, SIGTERM];

/// How long a wait for an answer goes on before it looks for a signal caught.
// @How often a wait for an answer looks for a signal,IMPL_ASKING_LOOK_AGAIN,impl,[CREQ_COMMAND_LETS_THE_RUN_GO_ON_A_SIGNAL],[DEC_ASKING_RUN_LOOKS_FOR_ITS_SIGNAL]
const LOOK_AGAIN: Duration = Duration::from_millis(100);

/// What standard input gave for one answer.
pub enum Given {
    /// The answer.
    Answer(String),
    /// The input ended, or could not be read for the reason given, before the
    /// line ending the answer; `part` when some of the answer had been read.
    Ended { part: bool, why: Option<String> },
}

/// What a run asking on standard input waits with: the switch giving the
/// signals of [`STOPPING`] their default action, and the last of them a handler
/// caught, by its number, or 0.
pub struct Waiting {
    outside: Arc<AtomicBool>,
    caught: Arc<AtomicUsize>,
}

impl Waiting {
    /// Each signal of [`STOPPING`] registered: its number kept first, then its
    /// default action taken while the run does not wait; or why one could not
    /// be registered.
    // @A stopping signal caught while the run waits and its default kept elsewhere,IMPL_ASKING_WAITING,impl,[CREQ_COMMAND_LETS_THE_RUN_GO_ON_A_SIGNAL, CREQ_COMMAND_SIGNAL_DURING_A_STEP_AS_BEFORE],[DEC_ASKING_RUN_LOOKS_FOR_ITS_SIGNAL]
    pub fn registered() -> std::io::Result<Self> {
        let waiting = Self::unregistered();
        for &signal in STOPPING {
            let number = usize::try_from(signal).unwrap_or_default();
            signal_hook::flag::register_usize(signal, Arc::clone(&waiting.caught), number)?;
            signal_hook::flag::register_conditional_default(signal, Arc::clone(&waiting.outside))?;
        }
        Ok(waiting)
    }

    /// A [`Waiting`] no signal reaches, its signals' default action on.
    fn unregistered() -> Self {
        Self {
            outside: Arc::new(AtomicBool::new(true)),
            caught: Arc::new(AtomicUsize::new(0)),
        }
    }

    /// One answer as `read` gives it on a thread of its own, `ask` called once
    /// the signals stop taking their default action, taken again once it comes;
    /// or the last signal caught until then, their default left off.
    // @An answer or a stopping signal waited for and the signal seen however close they come,IMPL_ASKING_WAIT,impl,[CREQ_COMMAND_LETS_THE_RUN_GO_ON_A_SIGNAL],[DEC_ASKING_RUN_LOOKS_FOR_ITS_SIGNAL]
    pub fn answer(
        &self,
        ask: impl FnOnce(),
        read: impl FnOnce() -> Given + Send + 'static,
    ) -> Result<Given, i32> {
        self.outside.store(false, Ordering::SeqCst);
        ask();
        let (sender, answers) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = sender.send(read());
        });
        let given = loop {
            match answers.recv_timeout(LOOK_AGAIN) {
                Ok(given) => break given,
                Err(RecvTimeoutError::Timeout) => match self.caught.load(Ordering::SeqCst) {
                    0 => {}
                    caught => return Err(number(caught)),
                },
                Err(RecvTimeoutError::Disconnected) => {
                    break Given::Ended {
                        part: false,
                        why: Some("nothing is left to read it".to_owned()),
                    };
                }
            }
        };
        self.outside.store(true, Ordering::SeqCst);
        match self.caught.load(Ordering::SeqCst) {
            0 => Ok(given),
            caught => {
                self.outside.store(false, Ordering::SeqCst);
                Err(number(caught))
            }
        }
    }
}

/// The number of the signal kept as `caught`.
fn number(caught: usize) -> i32 {
    i32::try_from(caught).unwrap_or(SIGTERM)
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

#[cfg(test)]
#[test]
fn raised_signal_ends_the_wait() {
    // Each signal raised in this process while nobody answers ends the wait by
    // its number, long before the answer comes, and the default stays off.
    for &signal in STOPPING {
        let waiting = Waiting::registered().unwrap();
        let begun = std::time::Instant::now();
        let got = waiting.answer(
            || signal_hook::low_level::raise(signal).unwrap(),
            || {
                std::thread::sleep(Duration::from_secs(20));
                Given::Answer("late\n".to_owned())
            },
        );
        assert!(matches!(got, Err(caught) if caught == signal), "{signal}");
        assert!(begun.elapsed() < Duration::from_secs(10), "{signal}");
        assert!(!waiting.outside.load(Ordering::SeqCst));
    }
}

#[cfg(test)]
#[test]
fn reader_gone_ends_the_input() {
    // A reader that ends without a word is an input that ended, not a wait
    // without end.
    let got = Waiting::unregistered().answer(|| (), || panic!("the reader is gone"));
    assert!(
        matches!(got, Ok(Given::Ended { part: false, why: Some(why) }) if why.contains("nothing is left"))
    );
}
