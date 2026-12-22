//! A model that knows each question of the workflow by its text and answers it as a scenario says, so
//! that a run takes the ways the scenario is written for and no other.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Write};
use std::net::{Ipv4Addr, TcpListener};
use std::path::Path;

use serde_json::{Value, json};

use crate::http::{Answer as Sent, Request};

/// The heading a prompt sets above its question, and the marks around the question.
const ASKED: &str = "\n\n## What is asked\n\n";

/// Answers chat requests on a free port of the loopback interface, whose address it prints, as the
/// file `scenario` says of the questions in the file `questions`, each a line of the file `log`; and
/// `/left` with the answers never given. It serves one request at a time until it is stopped.
// @A model answering each question of a workflow by its text,TRACE_MODEL_ANSWERS,trace,[],[DEC_SCENARIOS_ANSWER_BY_QUESTION]
pub fn serve(questions: &Path, scenario: &Path, log: &Path) -> Result<(), String> {
    let read = |path: &Path| -> Result<Value, String> {
        let text = fs::read_to_string(path).map_err(|why| format!("{}: {why}", path.display()))?;
        serde_json::from_str(&text).map_err(|why| format!("{}: {why}", path.display()))
    };
    let mut model = Model::read(&read(questions)?, &read(scenario)?)?;
    let mut log = File::create(log).map_err(|why| format!("{}: {why}", log.display()))?;
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(|why| why.to_string())?;
    let address = listener.local_addr().map_err(|why| why.to_string())?;
    println!("http://{address}/v1/");
    io::stdout().flush().map_err(|why| why.to_string())?;
    for mut stream in listener.incoming().flatten() {
        let Ok(Some(request)) = Request::read(&mut stream) else {
            continue;
        };
        let (status, body) = if request.path == "/left" {
            (200, model.never_given().join("\n"))
        } else {
            let asked = serde_json::from_slice(&request.body).unwrap_or_default();
            let (status, said, body) = match model.answer(&asked) {
                Ok(reply) => (200, reply.said, reply.body),
                Err(why) => {
                    let first = why.lines().next().unwrap_or_default();
                    let body = json!({"error": {"message": first}});
                    (400, format!("NO ANSWER: {why}"), body)
                }
            };
            writeln!(log, "{said}").map_err(|why| why.to_string())?;
            (status, body.to_string())
        };
        let answer = Sent {
            status,
            headers: vec![("Content-Type".to_owned(), "application/json".to_owned())],
            body: body.into_bytes(),
        };
        // A client gone before its answer is its own affair.
        let _ = answer.write(&mut stream);
    }
    Ok(())
}

/// One answer of a scenario, given where the prompt holds `when`, as often as `times` says.
struct Answer {
    when: Vec<String>,
    say: String,
    calls: Vec<(String, Value)>,
    times: usize,
    given: usize,
}

/// The scenario as far as it was gone through.
struct Model {
    /// Each question's text, its blanks run together, and its id.
    questions: Vec<(String, String)>,
    answers: BTreeMap<String, Vec<Answer>>,
    /// The calls still to be made before the answer to the question asked last is given.
    asked: usize,
}

/// What a request is answered with: the message, and the line saying which answer it was.
struct Reply {
    body: Value,
    said: String,
}

/// `text` with every run of blanks as one.
fn flowed(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Model {
    /// The scenario `answers`, an object of a list for each question's id, over `questions`, a list of
    /// `id` and `content`; or what is wrong with either.
    fn read(questions: &Value, answers: &Value) -> Result<Self, String> {
        let mut known = Vec::new();
        for question in questions.as_array().ok_or("the questions are no list")? {
            let (Some(id), Some(content)) = (question["id"].as_str(), question["content"].as_str())
            else {
                return Err(format!("a question without an id or a content: {question}"));
            };
            known.push((flowed(content), id.to_owned()));
        }
        let mut read = BTreeMap::new();
        for (id, list) in answers.as_object().ok_or("the scenario is no object")? {
            if !known.iter().any(|(_, known)| known == id) {
                return Err(format!("the scenario answers {id}, which is no question"));
            }
            let list = list.as_array().ok_or(format!("{id} has no list"))?;
            let list: Result<Vec<Answer>, String> =
                list.iter().map(|one| Answer::read(id, one)).collect();
            read.insert(id.clone(), list?);
        }
        Ok(Self {
            questions: known,
            answers: read,
            asked: 0,
        })
    }

    /// The reply to a chat request, or why the scenario has none.
    fn answer(&mut self, request: &Value) -> Result<Reply, String> {
        let messages = request["messages"].as_array().ok_or("no messages")?;
        let prompt = messages
            .iter()
            .find(|message| message["role"] == "user")
            .map(|message| text_of(&message["content"]))
            .ok_or("no prompt")?;
        let calls_made = messages.iter().filter(|m| m["role"] == "tool").count();
        let (_, asked) = prompt
            .split_once(ASKED)
            .ok_or("the prompt asks no question")?;
        let asked = flowed(asked.split("\n\n").next().unwrap_or_default());
        let id = self
            .questions
            .iter()
            .find(|(text, _)| *text == asked)
            .map(|(_, id)| id.clone())
            .ok_or(format!("no question reads: {asked}"))?;
        self.asked += 1;
        let list = self
            .answers
            .get_mut(&id)
            .ok_or(format!("the scenario has no answer to {id}"))?;
        let held = list.len();
        let at = list
            .iter()
            .position(|answer| {
                answer.given < answer.times && answer.when.iter().all(|w| prompt.contains(w))
            })
            .ok_or(format!(
                "none of the {held} answers to {id} is left for this prompt:\n{prompt}"
            ))?;
        let answer = &mut list[at];
        let message = match answer.calls.get(calls_made) {
            Some((name, arguments)) => json!({"role": "assistant", "content": Value::Null,
                "tool_calls": [{"id": format!("call-{}", self.asked), "type": "function",
                    "function": {"name": name, "arguments": arguments.to_string()}}]}),
            None => {
                answer.given += 1;
                json!({"role": "assistant", "content": answer.say})
            }
        };
        let calling = message.get("tool_calls").is_some();
        Ok(Reply {
            said: format!(
                "{id} {} {}",
                at + 1,
                if calling { "calls" } else { "answers" }
            ),
            body: json!({"id": "c", "object": "chat.completion", "created": 0, "model": "stub",
                "choices": [{"index": 0, "message": message,
                    "finish_reason": if calling { "tool_calls" } else { "stop" }}],
                "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}}),
        })
    }

    /// The answers of the scenario that were never given, by question and place; those given as often as
    /// is asked aside.
    fn never_given(&self) -> Vec<String> {
        self.answers
            .iter()
            .flat_map(|(id, list)| {
                list.iter()
                    .enumerate()
                    .filter(|(_, answer)| answer.given == 0)
                    .map(move |(at, _)| format!("{id} {}", at + 1))
            })
            .collect()
    }
}

impl Answer {
    /// An answer as written: a text, given once, or an object of `say`, `when`, a text or several,
    /// `calls`, a list of a tool's name and its arguments, and `times`, `"always"` or a number.
    fn read(id: &str, written: &Value) -> Result<Self, String> {
        if let Some(say) = written.as_str() {
            return Ok(Self {
                when: Vec::new(),
                say: say.to_owned(),
                calls: Vec::new(),
                times: 1,
                given: 0,
            });
        }
        let wrong = |what: &str| format!("an answer to {id} {what}: {written}");
        let when = match &written["when"] {
            Value::Null => Vec::new(),
            Value::String(one) => vec![one.clone()],
            Value::Array(all) => all
                .iter()
                .map(|one| one.as_str().map(str::to_owned))
                .collect::<Option<_>>()
                .ok_or_else(|| wrong("has a condition that is no text"))?,
            _ => return Err(wrong("has a condition that is no text")),
        };
        let mut calls = Vec::new();
        for call in written["calls"].as_array().into_iter().flatten() {
            let name = call[0].as_str().ok_or_else(|| wrong("calls no name"))?;
            calls.push((name.to_owned(), call[1].clone()));
        }
        let times = match &written["times"] {
            Value::Null => 1,
            Value::String(always) if always == "always" => usize::MAX,
            times => usize::try_from(times.as_u64().ok_or_else(|| wrong("is given no times"))?)
                .map_err(|_| wrong("is given too often"))?,
        };
        Ok(Self {
            when,
            say: written["say"]
                .as_str()
                .ok_or_else(|| wrong("says nothing"))?
                .to_owned(),
            calls,
            times,
            given: 0,
        })
    }
}

/// A message's content as text, whether one string or parts.
fn text_of(content: &Value) -> String {
    match content {
        Value::String(text) => text.clone(),
        Value::Array(parts) => parts.iter().filter_map(|p| p["text"].as_str()).collect(),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn questions() -> Value {
        json!([{"id": "QUESTION_A", "content": "What is\n   it?"}, {"id": "QUESTION_B", "content": "Which one?"}])
    }

    fn asking(question: &str, before: &str, results: usize) -> Value {
        let mut messages = vec![json!({"role": "user",
            "content": format!("{before}\n\n## What is asked\n\n{question}\n\nYour answer is one line.")})];
        for _ in 0..results {
            messages.push(json!({"role": "tool", "content": "seen"}));
        }
        json!({"messages": messages})
    }

    fn said(model: &mut Model, request: &Value) -> String {
        let reply = model.answer(request).expect("an answer");
        reply.body["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or("(calls)")
            .to_owned()
    }

    #[test]
    fn answers_in_order_and_by_what_is_shown() {
        let scenario = json!({"QUESTION_A": [{"when": "blue", "say": "sky"}, "first", {"say": "last", "times": "always"}]});
        let mut model = Model::read(&questions(), &scenario).expect("sound");
        assert_eq!(said(&mut model, &asking("What is it?", "red", 0)), "first");
        assert_eq!(said(&mut model, &asking("What is it?", "blue", 0)), "sky");
        assert_eq!(said(&mut model, &asking("What is it?", "blue", 0)), "last");
        assert_eq!(said(&mut model, &asking("What is it?", "", 0)), "last");
        assert!(model.never_given().is_empty());
    }

    #[test]
    fn calls_come_before_the_answer() {
        let scenario = json!({"QUESTION_B": [{"say": "this", "calls": [["read", {"path": "a"}], ["list", {"folder": "."}]]}]});
        let mut model = Model::read(&questions(), &scenario).expect("sound");
        for (results, name) in [(0, "read"), (1, "list")] {
            let reply = model
                .answer(&asking("Which one?", "", results))
                .expect("a call");
            let call = &reply.body["choices"][0]["message"]["tool_calls"][0]["function"];
            assert_eq!(call["name"], name);
            assert_eq!(reply.body["choices"][0]["finish_reason"], "tool_calls");
        }
        assert_eq!(model.never_given(), ["QUESTION_B 1"]);
        assert_eq!(said(&mut model, &asking("Which one?", "", 2)), "this");
    }

    #[test]
    fn what_the_scenario_leaves_out_is_said() {
        let mut model = Model::read(&questions(), &json!({"QUESTION_A": ["once"]})).expect("sound");
        let refused = |model: &mut Model, request: &Value| match model.answer(request) {
            Ok(reply) => panic!("answered: {}", reply.said),
            Err(why) => why,
        };
        said(&mut model, &asking("What is it?", "", 0));
        assert!(
            refused(&mut model, &asking("What is it?", "", 0)).contains("none of the 1 answers")
        );
        assert!(
            refused(&mut model, &asking("Which one?", "", 0)).contains("no answer to QUESTION_B")
        );
        assert!(refused(&mut model, &asking("Why?", "", 0)).contains("no question reads: Why?"));
        assert!(
            refused(
                &mut model,
                &json!({"messages": [{"role": "user", "content": "hi"}]})
            )
            .contains("asks no question")
        );
        for (scenario, wrong) in [
            (json!({"QUESTION_X": []}), "no question"),
            (
                json!({"QUESTION_A": [{"when": 1, "say": "x"}]}),
                "condition",
            ),
            (json!({"QUESTION_A": [{"when": "x"}]}), "says nothing"),
            (json!([]), "no object"),
        ] {
            let said = Model::read(&questions(), &scenario).err().expect("refused");
            assert!(said.contains(wrong), "{said}");
        }
    }
}
