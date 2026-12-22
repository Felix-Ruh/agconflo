//! GitHub's API as the commands use it, for one repository and one tracker. FOLDER holds seed.json,
//! the repository as git, the app's public key and cert.pem, and faults.json, read at each request;
//! the stub writes requests.log and state.json there. Ids are git's own, refusals GitHub's.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use crate::http::{Answer, Request, listen};
use crate::tls::Connection;

/// An answer that is no success: its status, GitHub's message and the errors beside it.
#[derive(Debug, PartialEq)]
struct Refusal {
    status: u16,
    message: String,
    errors: Vec<Value>,
}

type Answered = Result<(u16, Value), Refusal>;

fn refused<T>(status: u16, message: &str) -> Result<T, Refusal> {
    let (message, errors) = (message.to_owned(), Vec::new());
    Err(Refusal {
        status,
        message,
        errors,
    })
}

/// GitHub's 422 for a request whose fields it does not take, `message` among its errors.
fn invalid<T>(message: &str) -> Result<T, Refusal> {
    Err(Refusal {
        status: 422,
        message: "Validation Failed".to_owned(),
        errors: vec![json!({"code": "custom", "message": message})],
    })
}

/// What a token was asked for: the repository names it reaches and its permissions.
struct Reach {
    repositories: Vec<String>,
    permissions: Value,
}

struct Stub {
    folder: PathBuf,
    repository: String,
    tracker: String,
    client: String,
    tokens: HashMap<String, Reach>,
    pulls: BTreeMap<u64, Value>,
    issues: BTreeMap<u64, Value>,
    commits: usize,
    /// Each commit a ref has been at, as state.json shows it.
    shown: HashMap<String, Value>,
    always: Vec<Value>,
    planned: (Option<SystemTime>, Vec<Value>),
    used: HashMap<(bool, usize), u64>,
}

/// Serves until it is stopped.
// @What GitHub would refuse refused and what it would keep kept by git,TRACE_GITHUB_ANSWERS,trace,[],[DEC_COMMANDS_PROVED_AT_GITHUBS_NAME]
pub fn serve(folder: &Path) -> Result<(), String> {
    let mut stub = Stub::seeded(folder)?;
    stub.keep_state().map_err(|refusal| refusal.message)?;
    let (stub, folder) = (Arc::new(Mutex::new(stub)), folder.to_path_buf());
    listen(443, move |client| one(client, &stub, &folder))
}

/// One connection: its request answered as planned for it, or as GitHub would.
fn one(client: TcpStream, stub: &Mutex<Stub>, folder: &Path) -> io::Result<()> {
    let mut connection = Connection::accept(client, folder)?;
    let Some(request) = Request::read(&mut connection.output)? else {
        connection.end(true);
        return Ok(());
    };
    let (answer, fault) = stub
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .answered(&request);
    thread::sleep(Duration::from_secs(fault["sleep"].as_u64().unwrap_or(0)));
    let lost = fault["drop"] == true;
    if !lost {
        answer.write(&mut connection.input)?;
    }
    connection.end(lost);
    Ok(())
}

fn text<'a>(value: &'a Value, name: &str) -> &'a str {
    value[name].as_str().unwrap_or_default()
}

/// What `command` prints, given `input`; none where it fails.
fn ran(command: &mut Command, input: &[u8]) -> Option<Vec<u8>> {
    let piped = command.stdin(Stdio::piped()).stdout(Stdio::piped());
    let mut child = piped.stderr(Stdio::null()).spawn().ok()?;
    let (mut to, input) = (child.stdin.take()?, input.to_vec());
    let written = thread::spawn(move || to.write_all(&input));
    let output = child.wait_with_output().ok()?;
    let _ = written.join();
    output.status.success().then_some(output.stdout)
}

impl Stub {
    fn seeded(folder: &Path) -> Result<Stub, String> {
        let seed = fs::read_to_string(folder.join("seed.json"));
        let seed: Value = serde_json::from_str(&seed.map_err(|error| error.to_string())?)
            .map_err(|error| format!("seed.json: {error}"))?;
        let issues = seed["issues"]
            .as_object()
            .ok_or("seed.json names no issues")?;
        let tracker = text(&seed, "tracker").to_owned();
        let other = |number: u64| {
            let body = format!("About it.\r\nCloses {tracker}#{}\r\n", number + 9000);
            let head = format!("other/{number}");
            let pull = json!({"state": "open", "head": head, "base": "main", "body": body,
                "title": format!("Other {number}"), "draft": false, "comments": []});
            (number, pull)
        };
        Ok(Stub {
            folder: folder.to_path_buf(),
            repository: text(&seed, "repository").to_owned(),
            client: text(&seed, "client").to_owned(),
            tokens: HashMap::new(),
            pulls: (1..=120).map(other).collect(),
            issues: issues
                .iter()
                .filter_map(|(number, issue)| Some((number.parse().ok()?, issue.clone())))
                .collect(),
            commits: 0,
            shown: HashMap::new(),
            always: seed["always"].as_array().cloned().unwrap_or_default(),
            planned: (None, Vec::new()),
            used: HashMap::new(),
            tracker,
        })
    }

    /// What `request` is answered with, and the fault planned for it, null where none is.
    fn answered(&mut self, request: &Request) -> (Answer, Value) {
        let fault = self.fault(request);
        let sent = serde_json::from_slice(&request.body).unwrap_or(Value::Null);
        self.log(request, &sent);
        let made = if fault.is_null() || fault["after"] == true {
            let made = self.carried_out(request, &sent);
            made.and_then(|made| self.keep_state().map(|()| made))
        } else {
            Ok((0, Value::Null))
        };
        let (status, body) = made.unwrap_or_else(|refusal| {
            let mut body = json!({"message": refusal.message, "documentation_url": "https://docs.github.com/rest"});
            if !refusal.errors.is_empty() {
                body["errors"] = Value::Array(refusal.errors);
            }
            (refusal.status, body)
        });
        let body = fault.get("body").unwrap_or(&body).to_string();
        let mut headers = vec![("Content-Type".to_owned(), "application/json".to_owned())];
        for (name, value) in fault["headers"].as_object().into_iter().flatten() {
            headers.push((name.clone(), value.as_str().unwrap_or_default().to_owned()));
        }
        let planned = fault["status"]
            .as_u64()
            .and_then(|status| status.try_into().ok());
        let answer = Answer {
            status: planned.unwrap_or(status),
            headers,
            body: fault["text"]
                .as_str()
                .map_or(body, str::to_owned)
                .into_bytes(),
        };
        (answer, fault)
    }

    /// The first fault of faults.json, or of the seed's own, that is on `request` and has a time
    /// left; a file written anew has its times again.
    fn fault(&mut self, request: &Request) -> Value {
        let path = self.folder.join("faults.json");
        let written = fs::metadata(&path).and_then(|data| data.modified()).ok();
        if self.planned.0 != written {
            let text = fs::read(&path).unwrap_or_default();
            self.planned = (written, serde_json::from_slice(&text).unwrap_or_default());
            self.used.retain(|(always, _), _| *always);
        }
        let planned = self
            .planned
            .1
            .iter()
            .enumerate()
            .map(|(at, fault)| ((false, at), fault));
        let always = self
            .always
            .iter()
            .enumerate()
            .map(|(at, fault)| ((true, at), fault));
        for (key, fault) in planned.chain(always) {
            let used = self.used.entry(key).or_insert(0);
            if *used < fault["times"].as_u64().unwrap_or(1) && is_on(text(fault, "on"), request) {
                *used += 1;
                return fault.clone();
            }
        }
        Value::Null
    }

    fn log(&self, request: &Request, sent: &Value) {
        let query: BTreeMap<_, _> = request.query.iter().cloned().collect();
        let call = format!("{} {}", request.method, request.path);
        let line = json!({"call": call, "query": query, "sent": sent});
        let mut open = OpenOptions::new();
        let log = open
            .append(true)
            .create(true)
            .open(self.folder.join("requests.log"));
        let _ = log.and_then(|mut log| writeln!(log, "{line}"));
    }

    fn git(&self, args: &[&str], input: &[u8]) -> Option<Vec<u8>> {
        let mut git = Command::new("git");
        for role in ["AUTHOR", "COMMITTER"] {
            git.env(format!("GIT_{role}_NAME"), "app[bot]");
            git.env(format!("GIT_{role}_EMAIL"), "app@stub.invalid");
        }
        git.env("GIT_INDEX_FILE", self.folder.join("index"));
        ran(
            git.arg("--git-dir").arg(self.folder.join("git")).args(args),
            input,
        )
    }

    /// The one line git prints for `args`, none where it fails.
    fn line(&self, args: &[&str]) -> Option<String> {
        let printed = String::from_utf8(self.git(args, b"")?).ok()?;
        Some(printed.trim_end_matches('\n').to_owned())
    }

    fn is(&self, kind: &str, sha: &str) -> bool {
        self.line(&["cat-file", "-t", sha]).as_deref() == Some(kind)
    }

    /// Every ref of the repository with the commit it is at.
    fn refs(&self) -> Vec<(String, String)> {
        let listed = self.line(&["for-each-ref", "--format=%(refname) %(objectname)"]);
        let listed = listed.unwrap_or_default();
        let split = listed.lines().filter_map(|line| line.split_once(' '));
        split
            .map(|(name, sha)| (name.to_owned(), sha.to_owned()))
            .collect()
    }

    fn at(&self, name: &str) -> Option<String> {
        let mut refs = self.refs().into_iter();
        refs.find(|(found, _)| found == name).map(|(_, sha)| sha)
    }

    /// Writes state.json: each ref's commit with its files, how many commits were made, the pull
    /// requests and the issues.
    fn keep_state(&mut self) -> Result<(), Refusal> {
        let mut heads = BTreeMap::new();
        for (name, sha) in self.refs() {
            if let Some(commit) = self.shown.get(&sha) {
                heads.insert(name, commit.clone());
                continue;
            }
            let mut commit = self.commit(&sha)?;
            let listed = self
                .git(&["ls-tree", "-r", "-z", &sha], b"")
                .unwrap_or_default();
            let listed = String::from_utf8_lossy(&listed).into_owned();
            let files: BTreeMap<_, _> = listed
                .split_terminator('\0')
                .filter_map(|entry| entry.split_once('\t'))
                .map(|(about, path)| {
                    let about: Vec<_> = about.split(' ').collect();
                    (path, json!([about[0], about[2]]))
                })
                .collect();
            commit["files"] = json!(files);
            commit["tree"] = commit["tree"]["sha"].take();
            self.shown.insert(sha, commit.clone());
            heads.insert(name, commit);
        }
        let state = json!({"heads": heads, "commits": self.commits, "pulls": self.pulls, "issues": self.issues});
        let new = self.folder.join("state.new");
        let kept = fs::write(&new, state.to_string())
            .and_then(|()| fs::rename(&new, self.folder.join("state.json")));
        kept.or_else(|error| refused(500, &error.to_string()))
    }

    /// What is done for `request`, `sent` its body.
    fn carried_out(&mut self, request: &Request, sent: &Value) -> Answered {
        if request.header("host") != Some("api.github.com")
            || request.header("user-agent").is_none()
        {
            return refused(403, "Request forbidden by administrative rules.");
        }
        let version = request.header("x-github-api-version");
        if !matches!(version, Some("2022-11-28" | "2026-03-10")) {
            return refused(400, "Not a supported version");
        }
        if !request.body.is_empty() && sent.is_null() {
            return refused(400, "Problems parsing JSON");
        }
        let bearer = request.header("authorization").unwrap_or_default();
        let bearer = bearer.strip_prefix("Bearer ").unwrap_or_default();
        let parts: Vec<&str> = request
            .path
            .trim_start_matches('/')
            .splitn(6, '/')
            .collect();
        let method = request.method.as_str();
        match (method, &parts[..]) {
            ("POST", ["app", "installations", "77", "access_tokens"]) => self.token(bearer, sent),
            ("POST", ["graphql"]) => self.graphql(bearer, sent),
            ("GET", ["search", "issues"]) => self.search(bearer, request),
            (_, ["repos", owner, name, rest @ ..]) => {
                let call = Call {
                    repository: format!("{owner}/{name}"),
                    bearer,
                    request,
                    sent,
                };
                match (method, rest) {
                    (_, ["git", ..]) => self.git_data(method, &rest[1..], &call),
                    (_, ["pulls", ..]) => self.pull_requests(method, &rest[1..], &call),
                    (_, ["issues", ..]) => self.tracked(method, &rest[1..], &call),
                    _ => refused(404, "Not Found"),
                }
            }
            _ => refused(404, "Not Found"),
        }
    }

    /// A new token for what is asked, where the app's own token is one GitHub takes.
    fn token(&mut self, bearer: &str, sent: &Value) -> Answered {
        self.check_app(bearer)?;
        let own = [&self.repository, &self.tracker].map(|full| full.split('/').nth(1));
        let names = sent["repositories"].as_array().into_iter().flatten();
        let names: Vec<_> = names.filter_map(Value::as_str).collect();
        if names.is_empty() || !names.iter().all(|name| own.contains(&Some(*name))) {
            return refused(
                422,
                "There is at least one repository that does not exist or is not accessible to the parent installation.",
            );
        }
        let permissions = sent["permissions"].as_object().into_iter().flatten();
        for (name, level) in permissions {
            let granted = matches!(name.as_str(), "contents" | "issues" | "pull_requests");
            if !granted || !(level == "read" || level == "write") {
                return refused(
                    422,
                    "The permissions requested are not granted to this installation.",
                );
            }
        }
        let token = format!("ghs_STUB{:04}{}", self.tokens.len(), "x".repeat(28));
        let reach = Reach {
            repositories: names.into_iter().map(str::to_owned).collect(),
            permissions: sent["permissions"].clone(),
        };
        self.tokens.insert(token.clone(), reach);
        Ok((
            201,
            json!({"token": token, "permissions": sent["permissions"]}),
        ))
    }

    /// Refuses a token of the app that GitHub would: its form, its signature, its issuer, its dates.
    fn check_app(&self, token: &str) -> Result<(), Refusal> {
        let undecoded = "A JSON web token could not be decoded";
        let parts: Vec<&str> = token.split('.').collect();
        let [head, claims, signature] = parts[..] else {
            return refused(401, undecoded);
        };
        let [head_text, claims_text, signature] = [head, claims, signature].map(decoded);
        let head_text: Value = serde_json::from_slice(&head_text).unwrap_or_default();
        let said: Value = serde_json::from_slice(&claims_text).unwrap_or_default();
        let kept = self.folder.join("signature");
        let signed = fs::write(&kept, signature).is_ok()
            && ran(
                Command::new("openssl")
                    .args(["dgst", "-sha256", "-verify"])
                    .arg(self.folder.join("app.pub"))
                    .arg("-signature")
                    .arg(&kept),
                format!("{head}.{claims}").as_bytes(),
            )
            .is_some();
        if head_text["alg"] != "RS256" || !signed {
            return refused(401, undecoded);
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let date = |name: &str| said[name].as_u64().unwrap_or(0);
        if text(&said, "iss") != self.client {
            return refused(401, "Integration not found");
        }
        if date("iat") == 0 || date("iat") > now {
            return refused(
                401,
                "'Issued at' claim ('iat') must be an Integer representing the time that the assertion was issued",
            );
        }
        if date("exp") > now + 600 {
            return refused(
                401,
                "'Expiration time' claim ('exp') is too far in the future",
            );
        }
        if date("exp") <= now {
            return refused(
                401,
                "'Expiration time' claim ('exp') must be a numeric value representing the future time",
            );
        }
        Ok(())
    }

    /// Refuses a call whose token does not reach `repository`, or has not `level` of `permission`.
    fn allowed(
        &self,
        bearer: &str,
        repository: &str,
        permission: &str,
        level: &str,
    ) -> Result<(), Refusal> {
        let Some(reach) = self.tokens.get(bearer) else {
            return refused(401, "Bad credentials");
        };
        let known = repository == self.repository || repository == self.tracker;
        let name = repository.split('/').nth(1).unwrap_or_default();
        if !known || !reach.repositories.iter().any(|reached| reached == name) {
            return refused(404, "Not Found");
        }
        let has = text(&reach.permissions, permission);
        if has != "write" && has != level {
            return refused(403, "Resource not accessible by integration");
        }
        Ok(())
    }

    /// A commit as the API shows it.
    fn commit(&self, sha: &str) -> Result<Value, Refusal> {
        if sha.len() != 40 || !self.is("commit", sha) {
            return refused(404, "Not Found");
        }
        let shown = self
            .line(&["log", "-1", "--format=%T%n%P%n%B", sha])
            .unwrap_or_default();
        let mut lines = shown.splitn(3, '\n');
        let tree = lines.next().unwrap_or_default();
        let parents: Vec<_> = lines
            .next()
            .unwrap_or_default()
            .split_whitespace()
            .collect();
        let message = lines.next().unwrap_or_default();
        Ok(
            json!({"sha": sha, "tree": {"sha": tree}, "parents": parents, "message": message,
            "verification": {"verified": true, "reason": "valid"}}),
        )
    }

    fn git_data(&mut self, method: &str, rest: &[&str], call: &Call) -> Answered {
        let level = if method == "GET" { "read" } else { "write" };
        self.allowed(call.bearer, &call.repository, "contents", level)?;
        let sent = call.sent;
        match (method, rest) {
            ("GET", ["commits", sha]) => Ok((200, self.commit(sha)?)),
            ("POST", ["blobs"]) => {
                if text(sent, "encoding") != "base64" {
                    return refused(422, "Invalid request.");
                }
                let content = decoded(text(sent, "content"));
                let made = self.git(&["hash-object", "-w", "--stdin"], &content);
                Ok((
                    201,
                    json!({"sha": String::from_utf8_lossy(&made.unwrap_or_default()).trim()}),
                ))
            }
            ("POST", ["trees"]) => self.make_tree(sent),
            ("POST", ["commits"]) => self.make_commit(sent),
            ("GET", ["matching-refs", ..]) => {
                let start = format!("refs/{}", rest[1..].join("/"));
                let mut refs = self.refs();
                refs.retain(|(name, _)| name.starts_with(&start));
                Ok((
                    200,
                    refs.iter()
                        .map(|(name, sha)| shown_ref(name, sha))
                        .collect(),
                ))
            }
            ("GET", ["ref", ..]) => {
                let name = format!("refs/{}", rest[1..].join("/"));
                match self.at(&name) {
                    Some(sha) => Ok((200, shown_ref(&name, &sha))),
                    None => refused(404, "Not Found"),
                }
            }
            ("POST", ["refs"]) => {
                let (name, sha) = (text(sent, "ref"), text(sent, "sha"));
                if self.at(name).is_some() {
                    return refused(422, "Reference already exists");
                }
                self.moved(name, sha, 201)
            }
            ("PATCH", ["refs", ..]) => {
                let (name, sha) = (format!("refs/{}", rest[1..].join("/")), text(sent, "sha"));
                let Some(now) = self.at(&name) else {
                    return refused(422, "Reference does not exist");
                };
                let forward = self.git(&["merge-base", "--is-ancestor", &now, sha], b"");
                if forward.is_none() && sent["force"] != true {
                    return refused(422, "Update is not a fast forward");
                }
                self.moved(&name, sha, 200)
            }
            _ => refused(404, "Not Found"),
        }
    }

    fn moved(&self, name: &str, sha: &str, status: u16) -> Answered {
        let named = name.starts_with("refs/heads/") && self.is("commit", sha);
        if !named || self.git(&["update-ref", name, sha], b"").is_none() {
            return refused(422, "Object does not exist");
        }
        Ok((status, shown_ref(name, sha)))
    }

    /// The tree `sent` asks for: its base's with each entry put in, or taken out where it names no id.
    fn make_tree(&self, sent: &Value) -> Answered {
        if self
            .git(&["read-tree", text(sent, "base_tree")], b"")
            .is_none()
        {
            return refused(404, "Not Found");
        }
        let listed = self.git(&["ls-files", "-z"], b"").unwrap_or_default();
        let listed = String::from_utf8_lossy(&listed).into_owned();
        let there: BTreeSet<&str> = listed.split_terminator('\0').collect();
        let mut entries = Vec::new();
        for entry in sent["tree"].as_array().into_iter().flatten() {
            let (path, mode) = (text(entry, "path"), text(entry, "mode"));
            if !["100644", "100755", "040000", "160000", "120000"].contains(&mode) {
                return refused(422, "Must supply a valid tree.mode");
            }
            let Some(sha) = entry["sha"].as_str() else {
                if !there.contains(path) {
                    return refused(422, "GitRPC::BadObjectState");
                }
                entries.extend(format!("0 {}\t{path}\0", "0".repeat(40)).into_bytes());
                continue;
            };
            if text(entry, "type") == "blob" && !self.is("blob", sha) {
                return refused(422, &format!("tree.sha {sha} is not a valid blob"));
            }
            entries.extend(format!("{mode} {sha}\t{path}\0").into_bytes());
        }
        let put = self.git(&["update-index", "-z", "--index-info"], &entries);
        match put.and_then(|_| self.line(&["write-tree"])) {
            Some(sha) => Ok((201, json!({"sha": sha}))),
            None => refused(422, "The tree could not be written"),
        }
    }

    fn make_commit(&mut self, sent: &Value) -> Answered {
        let tree = text(sent, "tree");
        if !self.is("tree", tree) {
            return refused(422, "Tree SHA does not exist");
        }
        let mut args = vec!["commit-tree", tree, "-F", "-"];
        for parent in sent["parents"].as_array().into_iter().flatten() {
            let parent = parent.as_str().unwrap_or_default();
            if !self.is("commit", parent) {
                return refused(422, "Parent SHA does not exist or is not a commit object");
            }
            args.extend(["-p", parent]);
        }
        let made = self
            .git(&args, text(sent, "message").as_bytes())
            .unwrap_or_default();
        self.commits += 1;
        Ok((201, self.commit(String::from_utf8_lossy(&made).trim())?))
    }

    fn shown_pull(&self, number: u64) -> Value {
        let mut pull = self.pulls.get(&number).cloned().unwrap_or_default();
        pull["number"] = json!(number);
        pull["node_id"] = json!(format!("PR_node{number}"));
        for end in ["head", "base"] {
            pull[end] = json!({"ref": pull[end]});
        }
        pull
    }

    fn pull_requests(&mut self, method: &str, rest: &[&str], call: &Call) -> Answered {
        let level = if method == "GET" { "read" } else { "write" };
        self.allowed(call.bearer, &call.repository, "pull_requests", level)?;
        let sent = call.sent;
        match (method, rest) {
            ("GET", []) => {
                let state = call.request.field("state").unwrap_or("open");
                let head = call.request.field("head").map(|head| {
                    let (owner, branch) = head.split_once(':').unwrap_or_default();
                    (self.repository.starts_with(&format!("{owner}/")), branch)
                });
                let newest = self.pulls.iter().rev().filter(|(_, pull)| {
                    let wanted =
                        head.is_none_or(|(own, branch)| own && text(pull, "head") == branch);
                    (state == "all" || text(pull, "state") == state) && wanted
                });
                let rows = newest.map(|(number, _)| self.shown_pull(*number)).collect();
                Ok((200, paged(call.request, rows)))
            }
            ("POST", []) => self.open(sent),
            ("PATCH", [number]) => {
                let number = number.parse().unwrap_or(0);
                let (title, body) = (text(sent, "title"), text(sent, "body"));
                if title.chars().count() > 256 || body.chars().count() > 65536 {
                    return invalid("body is too long (maximum is 65536 characters)");
                }
                let Some(pull) = self.pulls.get_mut(&number) else {
                    return refused(404, "Not Found");
                };
                pull["title"] = json!(title);
                pull["body"] = json!(body);
                Ok((200, self.shown_pull(number)))
            }
            _ => refused(404, "Not Found"),
        }
    }

    fn open(&mut self, sent: &Value) -> Answered {
        let (head, base) = (text(sent, "head"), text(sent, "base"));
        let [from, to] = [head, base].map(|name| self.at(&format!("refs/heads/{name}")));
        let (Some(from), Some(to)) = (from, to) else {
            return Err(Refusal {
                status: 422,
                message: "Validation Failed".to_owned(),
                errors: vec![
                    json!({"resource": "PullRequest", "field": "base", "code": "invalid"}),
                ],
            });
        };
        if self
            .git(&["merge-base", "--is-ancestor", &from, &to], b"")
            .is_some()
        {
            return invalid(&format!("No commits between {base} and {head}"));
        }
        let taken = |pull: &Value| text(pull, "head") == head && text(pull, "state") == "open";
        if self.pulls.values().any(taken) {
            return invalid(&format!("A pull request already exists for {head}."));
        }
        let number = self
            .pulls
            .keys()
            .max()
            .map_or(501, |last| (*last).max(500) + 1);
        let pull = json!({"state": "open", "head": head, "base": base, "title": sent["title"],
            "body": sent["body"], "draft": sent["draft"], "comments": []});
        self.pulls.insert(number, pull);
        Ok((201, self.shown_pull(number)))
    }

    /// A pull request marked ready, a fault of GraphQL's in an answer of status 200.
    fn graphql(&mut self, bearer: &str, sent: &Value) -> Answered {
        let Some(reach) = self.tokens.get(bearer) else {
            return refused(401, "Bad credentials");
        };
        let failed =
            |message: &str| Ok((200, json!({"data": null, "errors": [{"message": message}]})));
        if text(&reach.permissions, "pull_requests") != "write" {
            return failed("Resource not accessible by integration");
        }
        let id = text(&sent["variables"], "id").strip_prefix("PR_node");
        let pull = id.and_then(|id| self.pulls.get_mut(&id.parse().ok()?));
        match pull {
            Some(pull) if text(sent, "query").contains("markPullRequestReadyForReview") => {
                pull["draft"] = json!(false);
                Ok((
                    200,
                    json!({"data": {"markPullRequestReadyForReview": {"pullRequest": {"isDraft": false}}}}),
                ))
            }
            _ => failed("Could not resolve to a node with the global id."),
        }
    }

    fn tracked(&mut self, method: &str, rest: &[&str], call: &Call) -> Answered {
        let sent = call.sent;
        let number = rest.first().and_then(|number| number.parse::<u64>().ok());
        let on_pull = number.is_some_and(|number| self.pulls.contains_key(&number));
        let commented = on_pull && call.repository == self.repository;
        let permission = if commented { "pull_requests" } else { "issues" };
        let level = if method == "GET" { "read" } else { "write" };
        self.allowed(call.bearer, &call.repository, permission, level)?;
        let too_long = text(sent, "body").chars().count() > 65536;
        match (method, rest, number) {
            ("GET", [_], Some(number)) => self.shown_issue(number),
            ("GET", [_, "comments"], Some(number)) => {
                let comments = self
                    .issues
                    .get(&number)
                    .map(|issue| issue["comments"].clone());
                let comments = comments.unwrap_or_default();
                let rows = comments.as_array().into_iter().flatten();
                let rows =
                    rows.map(|body| json!({"created_at": "2026-12-01T10:00:00Z", "body": body}));
                Ok((200, paged(call.request, rows.collect())))
            }
            ("POST", [_, "comments"], Some(number)) if commented => {
                if too_long {
                    return invalid("body is too long (maximum is 65536 characters)");
                }
                let pull = self.pulls.get_mut(&number);
                let comments = pull.and_then(|pull| pull["comments"].as_array_mut());
                comments
                    .into_iter()
                    .for_each(|all| all.push(sent["body"].clone()));
                Ok((201, json!({"id": 1})))
            }
            ("POST", [], None) => {
                let title = text(sent, "title");
                if title.is_empty() || title.chars().count() > 256 || too_long {
                    return invalid("title is too long (maximum is 256 characters)");
                }
                let number = self.issues.keys().max().map_or(1, |last| last + 1);
                self.issues
                    .insert(number, json!({"title": title, "body": sent["body"]}));
                Ok((201, json!({"number": number})))
            }
            _ => refused(404, "Not Found"),
        }
    }

    fn shown_issue(&self, number: u64) -> Answered {
        let Some(issue) = self.issues.get(&number) else {
            return refused(404, "Not Found");
        };
        if issue["gone"] == true {
            return refused(410, "This issue was deleted");
        }
        let comments = issue["comments"].as_array().map_or(0, Vec::len);
        let mut shown = json!({"number": number, "state": "open", "title": issue["title"], "body": issue["body"],
            "comments": issue["counted"].as_u64().unwrap_or(comments as u64)});
        if issue["pull"] == true {
            shown["pull_request"] = json!({"url": "https://api.github.com/pulls"});
        }
        Ok((200, shown))
    }

    /// The issues of the repository `q` names holding every word of it, or any where OR joins them.
    fn search(&self, bearer: &str, request: &Request) -> Answered {
        let asked: Vec<&str> = request
            .field("q")
            .unwrap_or_default()
            .split_whitespace()
            .collect();
        let repository = asked.iter().find_map(|word| word.strip_prefix("repo:"));
        self.allowed(bearer, repository.unwrap_or_default(), "issues", "read")?;
        if !asked.contains(&"is:issue") {
            return refused(422, "Query must include 'is:issue' or 'is:pull-request'");
        }
        if asked
            .iter()
            .filter(|word| ["AND", "OR", "NOT"].contains(*word))
            .count()
            > 5
        {
            return invalid("More than five AND / OR / NOT operators were used.");
        }
        let words = asked
            .iter()
            .filter(|word| !word.contains(':') && **word != "OR");
        let words: Vec<_> = words.map(|word| word.to_lowercase()).collect();
        let any = asked.contains(&"OR");
        let mut rows = Vec::new();
        for (number, issue) in &self.issues {
            let held = format!("{} {}", text(issue, "title"), text(issue, "body")).to_lowercase();
            let mut found = words.iter().map(|word| held.contains(word.as_str()));
            let matches = if any {
                found.any(|found| found)
            } else {
                found.all(|found| found)
            };
            if matches && issue["pull"] != true {
                let state = issue["state"].as_str().unwrap_or("open");
                rows.push(json!({"number": number, "title": issue["title"], "state": state, "body": issue["body"]}));
            }
        }
        let count = rows.len();
        let items = paged(request, rows);
        Ok((
            200,
            json!({"total_count": count, "incomplete_results": false, "items": items}),
        ))
    }
}

/// One call on a repository: the token it came with, the request and its body.
struct Call<'a> {
    repository: String,
    bearer: &'a str,
    request: &'a Request,
    sent: &'a Value,
}

/// Whether a fault planned on `on` is on `request`: its method, then a part of its path, the path's
/// end where the part ends in $, then a text its body holds.
fn is_on(on: &str, request: &Request) -> bool {
    let mut words = on.splitn(3, ' ');
    let mut next = || words.next().unwrap_or_default();
    let (method, path, body) = (next(), next(), next());
    let there = match path.strip_suffix('$') {
        Some(end) => request.path.ends_with(end),
        None => request.path.contains(path),
    };
    method == request.method && there && String::from_utf8_lossy(&request.body).contains(body)
}

fn shown_ref(name: &str, sha: &str) -> Value {
    json!({"ref": name, "object": {"sha": sha, "type": "commit"}})
}

/// The page of `rows` that `request` asks for, 30 to a page unless it says how many.
fn paged(request: &Request, rows: Vec<Value>) -> Value {
    let asked = |name, usual| {
        request
            .field(name)
            .and_then(|n| n.parse().ok())
            .unwrap_or(usual)
    };
    let (size, page): (usize, usize) = (asked("per_page", 30), asked("page", 1));
    rows.into_iter()
        .skip(size * page.saturating_sub(1))
        .take(size)
        .collect()
}

/// What `text` says in base64 of either alphabet, padded or not; nothing where it is none.
fn decoded(text: &str) -> Vec<u8> {
    let mut plain = text.replace('-', "+").replace('_', "/");
    while plain.len() % 4 != 0 {
        plain.push('=');
    }
    let mut openssl = Command::new("openssl");
    ran(openssl.args(["base64", "-d", "-A"]), plain.as_bytes()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fault_on_what_it_names() {
        let request = Request {
            method: "POST".to_owned(),
            path: "/repos/o/t/issues".to_owned(),
            target: String::new(),
            query: Vec::new(),
            headers: Vec::new(),
            body: b"{\"title\": \"Slow to file\"}".to_vec(),
        };
        for on in [
            "POST /issues",
            "POST issues$",
            "POST /repos/o/t/issues$ Slow to file",
        ] {
            assert!(is_on(on, &request), "{on}");
        }
        for on in [
            "GET /issues",
            "POST /pulls",
            "POST /repos$",
            "POST issues$ Quick",
            "",
        ] {
            assert!(!is_on(on, &request), "{on}");
        }
    }
}
