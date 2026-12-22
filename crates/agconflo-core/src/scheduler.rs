//! The run scheduler: from a definition, the arguments a run was started with
//! and what has been produced so far, which instance may activate next and what
//! that activation carries - the same answer however a run reached them.

use std::collections::{HashMap, HashSet};

use crate::clock::{Clock, Clocks, Edge, Of, Source};
use crate::routes::{NONE, Taken, Went};
use crate::run::Arguments;
use crate::workflow::{Binding, NodeInstance, WorkflowDefinition};
use crate::{Context, ContextType};

/// What each instance of a run has produced, pass by pass, what each one read
/// from was given, and the branch each router took - with the passes each
/// instance runs on and the first context each binding declaring one gives.
#[derive(Clone, Debug, Default)]
pub(crate) struct Passes {
    clocks: Clocks,
    /// The first context of each binding declaring one, by its instance and
    /// the parameter it fills.
    firsts: HashMap<(String, String), Context>,
    /// What each binding declaring it reads where its sources are not made, by the same.
    otherwise: HashMap<(String, String), Context>,
    /// Each instance's own outputs, the output of its pass `k` at `k`.
    outputs: HashMap<String, Vec<Context>>,
    /// Each router's inputs on each of its passes, and those of each instance `handing_on`
    /// names, a list it takes part by part whole.
    given: HashMap<String, Vec<Vec<(String, Context)>>>,
    /// Every instance an input of which a binding or an ending of the workflow takes.
    handing_on: HashSet<String>,
    /// The branch each router took on each of its passes, by its position
    /// among the branches its instance declares, or none where it named
    /// nothing.
    routes: HashMap<String, Vec<Option<usize>>>,
    /// Each instance that has a binding taken part by part, and the parameter
    /// that binding fills.
    each: HashMap<String, String>,
    /// For each of those, the outputs of the parts of its pass under way, in the parts' order,
    /// each with the position of the ending it reached, 0 where its node type declares none.
    items: HashMap<String, Vec<(usize, Context)>>,
    /// For each of those taking no more than a number of its list's parts, that number.
    most: HashMap<String, usize>,
    /// For each of those whose list goes on at endings it names, those endings, each by its
    /// position among its node type's and its name, in the order declared.
    goes_on: HashMap<String, Vec<(usize, String)>>,
    /// For each pass such a list was gone through on, by the instance and the pass, what the
    /// parts ending at each of those endings were composed into, by the ending's position.
    gone_on: HashMap<(String, usize), Vec<(usize, Context)>>,
    /// Every instance declaring its failure, whose passes each take the branch of its output
    /// or of its failure.
    failing: HashSet<String>,
    /// Every instance whose node type declares endings, whose passes each take the branch of the
    /// ending reached.
    ending: HashSet<String>,
    /// Every instance an activation of its own was accepted for.
    activated: HashSet<String>,
    /// The instances gathered since an activation's output or route was last
    /// accepted.
    gathered_since: HashSet<String>,
    /// Each instance taking its list in rounds, with its binding's parameter, the most rounds and
    /// every instance of their cycle.
    rounds: HashMap<String, (NodeInstance, String, u64, Vec<String>)>,
    /// For each of those, the outputs of every part of the rounds gathered so far, in order, as
    /// `items` holds them.
    so_far: HashMap<String, Vec<(usize, Context)>>,
    /// The pass of its loop each pass an instance has run was, in order: 0 on the run's one.
    ran_on: HashMap<String, Vec<usize>>,
    /// The last pass of each loop anything on it has run.
    reached: HashMap<usize, usize>,
}

/// The outputs of every part taken on one pass of an instance taken part by part, due to be
/// composed: in the parts' order, apart for each ending its list goes on at, with that list's
/// separator, the instance's type, and of a list taken short the parts taken and those it has.
#[derive(Clone, Debug)]
pub(crate) struct Gathering {
    pub(crate) instance: String,
    pub(crate) parts: Vec<Context>,
    pub(crate) going_on: Vec<(String, Vec<Context>)>,
    pub(crate) short: Option<(usize, usize)>,
    pub(crate) separator: String,
    pub(crate) output: ContextType,
    /// What the instance was given on that pass, the list whole, where something reads an input
    /// of it; empty otherwise.
    pub(crate) given: Vec<(String, Context)>,
}

impl Passes {
    /// The passes of a run of `definition` whose bindings declaring a first
    /// context give `firsts`, by instance and parameter, before anything has
    /// run.
    pub(crate) fn new(
        definition: &WorkflowDefinition,
        firsts: HashMap<(String, String), Context>,
    ) -> Self {
        let each = definition
            .instances
            .iter()
            .filter_map(|instance| {
                let binding = instance.bindings.iter().find(|binding| binding.each)?;
                Some((instance.name.clone(), binding.parameter.clone()))
            })
            .collect();
        let failing = definition
            .instances
            .iter()
            .filter(|instance| instance.failed.is_some())
            .map(|instance| instance.name.clone())
            .collect();
        let ending = definition
            .instances
            .iter()
            .filter(|instance| {
                definition.node_types.iter().any(|declared| {
                    declared.name == instance.node_type && !declared.endings.is_empty()
                })
            })
            .map(|instance| instance.name.clone())
            .collect();
        let most = definition
            .instances
            .iter()
            .filter_map(|instance| {
                let mut bindings = instance.bindings.iter();
                let most = bindings.find(|binding| binding.each)?.most?;
                let most = usize::try_from(most).unwrap_or(usize::MAX);
                Some((instance.name.clone(), most))
            })
            .collect();
        let goes_on = definition
            .instances
            .iter()
            .filter(|instance| !instance.goes_on().is_empty())
            .filter_map(|instance| {
                let mut types = definition.node_types.iter();
                let declared = types.find(|declared| declared.name == instance.node_type)?;
                let endings = declared.endings.iter().cloned().enumerate();
                let named = endings.filter(|(_, ending)| instance.goes_on().contains(ending));
                Some((instance.name.clone(), named.collect()))
            })
            .collect();
        // @Each instance an input of which something takes found,IMPL_SCHEDULER_HANDING_ON,impl,[CREQ_SCHEDULER_GIVES_AN_INPUT],[DEC_INPUT_OF_ANY_STEP]
        let bindings = definition.instances.iter().flat_map(|own| &own.bindings);
        let handing_on = bindings
            .flat_map(Binding::sources)
            .filter(|(_, input, _, _)| input.is_some())
            .map(|(source, _, _, _)| source.to_owned())
            .chain(
                definition
                    .endings
                    .iter()
                    .filter(|ending| ending.input.is_some())
                    .map(|ending| ending.instance.clone()),
            )
            .collect();
        let clocks = Clocks::new(definition);
        let rounds = definition
            .instances
            .iter()
            .filter_map(|instance| {
                let rounds = clocks
                    .rounds_of(&instance.name)
                    .filter(|rounds| rounds.instance == instance.name)?;
                let members = definition
                    .instances
                    .iter()
                    .filter(|member| {
                        clocks
                            .rounds_of(&member.name)
                            .is_some_and(|theirs| theirs.instance == instance.name)
                    })
                    .map(|member| member.name.clone())
                    .collect();
                Some((
                    instance.name.clone(),
                    (
                        instance.clone(),
                        rounds.parameter.clone(),
                        rounds.cap,
                        members,
                    ),
                ))
            })
            .collect();
        Self {
            clocks,
            firsts,
            each,
            failing,
            ending,
            most,
            goes_on,
            handing_on,
            rounds,
            ..Self::default()
        }
    }

    /// What `given` says `instance` was given on its next pass, held for whatever takes an input
    /// of it, where something does.
    fn hold(&mut self, instance: &str, given: impl FnOnce() -> Vec<(String, Context)>) {
        if self.handing_on.contains(instance) {
            let passes = self.given.entry(instance.to_owned()).or_default();
            passes.push(given());
        }
    }

    /// The same passes, whose bindings declaring what is read otherwise give `otherwise`, by
    /// instance and parameter.
    pub(crate) fn reading(mut self, otherwise: HashMap<(String, String), Context>) -> Self {
        self.otherwise = otherwise;
        self
    }

    /// The parts of `list` that `instance` takes: its first ones, where it names a most.
    // @No part of a list taken past the most its binding names,IMPL_SCHEDULER_MOST,impl,[CREQ_SCHEDULER_TAKES_NO_FURTHER],[DEC_LIST_TAKEN_SHORT_BY_ITS_BINDING]
    fn taken<'c>(&self, instance: &str, list: &'c Context) -> &'c [Context] {
        let parts = list.parts();
        let most = self.most.get(instance).copied().unwrap_or(usize::MAX);
        &parts[..parts.len().min(most)]
    }

    /// Whether the rounds the instance `rounds` takes its list in have ended: a pass after the
    /// first whose list is there and has no part, or every instance of their cycle has run as many
    /// passes as the most rounds.
    // @Rounds ended by an empty list after the first or by their cap,IMPL_SCHEDULER_ROUNDS_ENDED,impl,[CREQ_SCHEDULER_ENDS_THE_ROUNDS],[DEC_ROUNDS_END_ON_AN_EMPTY_LIST]
    fn ended(&self, rounds: &str) -> bool {
        let Some((node, parameter, cap, members)) = self.rounds.get(rounds) else {
            return false;
        };
        if self.runs(rounds) == 0 {
            return false;
        }
        let capped = |member: &String| u64::try_from(self.runs(member)).unwrap_or(u64::MAX) >= *cap;
        if members.iter().all(capped) {
            return true;
        }
        node.bindings
            .iter()
            .find(|binding| binding.parameter == *parameter)
            .and_then(|binding| self.input(node, binding, self.next_pass(rounds)?))
            .is_some_and(|list| list.parts().is_empty())
    }

    /// Whether what `instance` has made last is there to end a run with: always, but for an
    /// instance on a cycle in rounds, which it is once they have ended.
    // @An output made in rounds ending no run before they end,IMPL_SCHEDULER_SETTLED,impl,[CREQ_RUN_ENDS_ONCE_ROUNDS_HAVE],[DEC_ROUNDS_READ_ONCE_ENDED]
    pub(crate) fn settled(&self, instance: &str) -> bool {
        let rounds = self.clocks.rounds_of(instance);
        rounds.is_none_or(|rounds| self.ended(&rounds.instance))
    }

    /// The instance whose rounds `source` is on, where `instance` is off their cycle.
    fn off_rounds(&self, instance: &str, source: &str) -> Option<&str> {
        let rounds = self.clocks.rounds_of(source)?;
        self.clocks
            .rounds_of(instance)
            .is_none_or(|own| own.instance != rounds.instance)
            .then_some(rounds.instance.as_str())
    }

    /// Whether `instance` runs no pass `pass`: past the most rounds of its cycle, or, for the
    /// instance taking its list in them, once they have ended.
    // @No pass run past the rounds' end,IMPL_SCHEDULER_ROUNDS_STOPPED,impl,[CREQ_SCHEDULER_ENDS_THE_ROUNDS],[DEC_ROUNDS_END_ON_AN_EMPTY_LIST]
    fn past_the_rounds(&self, instance: &str, pass: usize) -> bool {
        self.clocks.rounds_of(instance).is_some_and(|rounds| {
            u64::try_from(pass).unwrap_or(u64::MAX) >= rounds.cap
                || (rounds.instance == instance && self.ended(instance))
        })
    }

    /// Record that `activation`, an instance's own, produced `output` as its
    /// instance's next pass - or, for an instance taken part by part, as the
    /// output of its pass's next part.
    // @An output held as its instance's next pass,IMPL_RUN_WALKS_EVERY_EDGE,impl,[CREQ_RUN_WALKS_EVERY_EDGE],[DEC_PASS_CLOCKS, DEC_ONE_GRAPH, DEC_EACH_PART_ON_A_PASS]
    pub(crate) fn produced(&mut self, activation: &Activation, output: &Context) {
        if self.each.contains_key(&activation.instance) {
            self.part(activation, output, 0);
            return;
        }
        self.activated.insert(activation.instance.clone());
        self.gathered_since.clear();
        self.ran(&activation.instance);
        self.hold(&activation.instance, || activation.whole());
        self.outputs
            .entry(activation.instance.clone())
            .or_default()
            .push(output.clone());
        if self.failing.contains(&activation.instance) {
            self.routes
                .entry(activation.instance.clone())
                .or_default()
                .push(Some(0));
        }
    }

    /// Record `output` as the next part's of the pass under way of `activation`'s instance, made
    /// at the ending `at`, 0 where its node type declares none.
    fn part(&mut self, activation: &Activation, output: &Context, at: usize) {
        self.activated.insert(activation.instance.clone());
        self.gathered_since.clear();
        let items = self.items.entry(activation.instance.clone()).or_default();
        items.push((at, output.clone()));
    }

    /// Record that `activation`, whose node type declares endings, produced `output` at the
    /// ending `at`: its next pass, on that ending's branch; taken part by part, its next part's,
    /// or where the list does not go on, its pass's, no later part taken and nothing gathered.
    // @An ending reached held as its instance's route and a list going on or stopped at it,IMPL_SCHEDULER_ENDING_REACHED,impl,[CREQ_SCHEDULER_GIVES_THE_ENDING_TAKEN, CREQ_SCHEDULER_PART_ENDING_ELSEWHERE, CREQ_SCHEDULER_LIST_GOES_ON],[DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE, DEC_LIST_GOES_ON_AT_NAMED_ENDINGS]
    pub(crate) fn produced_at(&mut self, activation: &Activation, output: &Context, at: usize) {
        let instance = activation.instance.clone();
        if self.each.contains_key(&instance) {
            let named = self.goes_on.get(&instance).into_iter().flatten();
            if at == 0 || named.clone().any(|(own, _)| *own == at) {
                self.part(activation, output, at);
                return;
            }
            self.activated.insert(instance.clone());
            self.gathered_since.clear();
            self.items.remove(&instance);
        } else {
            self.activated.insert(instance.clone());
            self.gathered_since.clear();
        }
        self.ran(&instance);
        self.hold(&instance, || activation.whole());
        self.outputs
            .entry(instance.clone())
            .or_default()
            .push(output.clone());
        self.routes.entry(instance).or_default().push(Some(at));
    }

    /// Record that `activation`, of an instance declaring its failure, failed with `failure` as
    /// its instance's next pass, on that instance's branch of failures.
    // @A failure held as its instance's next pass on its branch of failures,IMPL_SCHEDULER_PASS_FAILED,impl,[CREQ_SCHEDULER_GIVES_PASS_FAILURE],[DEC_PASS_FAILURE_A_BRANCH, DEC_PASS_CLOCKS]
    pub(crate) fn failed(&mut self, activation: &Activation, failure: &Context) {
        self.activated.insert(activation.instance.clone());
        self.gathered_since.clear();
        self.ran(&activation.instance);
        self.hold(&activation.instance, || activation.whole());
        self.outputs
            .entry(activation.instance.clone())
            .or_default()
            .push(failure.clone());
        self.routes
            .entry(activation.instance.clone())
            .or_default()
            .push(Some(1));
    }

    /// Record `composed`, the outputs of every part of a pass of `instance`, as its next pass,
    /// beside it `going_on`, those of the parts ending at each ending its list goes on at, by that
    /// ending's name, and `given`, what the instance was given on it.
    // @The composition of a pass's parts held as its instance's next pass,IMPL_SCHEDULER_GATHERED,impl,[CREQ_RUN_GATHERS],[DEC_EACH_PART_ON_A_PASS, DEC_NO_GATHERING_WITHOUT_PROGRESS]
    pub(crate) fn gathered(
        &mut self,
        instance: &str,
        composed: &Context,
        going_on: &[(String, Context)],
        given: Vec<(String, Context)>,
    ) {
        self.hold(instance, || given);
        let parts = self.items.remove(instance).unwrap_or_default();
        if let Some(named) = self.goes_on.get(instance) {
            let of = |name: &str| going_on.iter().find(|(own, _)| own == name);
            let made = named
                .iter()
                .filter_map(|(at, name)| Some((*at, of(name)?.1.clone())))
                .collect();
            let pass = self.outputs.get(instance).map_or(0, Vec::len);
            self.gone_on.insert((instance.to_owned(), pass), made);
        }
        if self.rounds.contains_key(instance) {
            self.so_far
                .entry(instance.to_owned())
                .or_default()
                .extend(parts);
        }
        self.gathered_since.insert(instance.to_owned());
        self.ran(instance);
        self.outputs
            .entry(instance.to_owned())
            .or_default()
            .push(composed.clone());
        if self.ending.contains(instance) {
            self.routes
                .entry(instance.to_owned())
                .or_default()
                .push(Some(0));
        }
    }

    /// Record that `activation`, a router's own, took `branch` as its
    /// instance's next pass, none where it named nothing, with the inputs it
    /// was given, which are what its edges carry.
    // @A router's inputs held with the branch it took as its next pass,IMPL_RUN_ROUTER_PASS,impl,[CREQ_RUN_WALKS_ROUTED],[DEC_PASS_CLOCKS, DEC_ROUTER_PASSES_ON_ITS_INPUTS]
    pub(crate) fn routed(&mut self, activation: &Activation, branch: Option<usize>) {
        let instance = activation.instance.clone();
        self.activated.insert(instance.clone());
        self.gathered_since.clear();
        self.ran(&instance);
        self.given
            .entry(instance.clone())
            .or_default()
            .push(activation.inputs.clone());
        self.routes.entry(instance).or_default().push(branch);
    }

    /// The latest output of `instance`, when it has produced one.
    pub(crate) fn latest(&self, instance: &str) -> Option<&Context> {
        self.outputs.get(instance).and_then(|made| made.last())
    }

    /// The context `instance` was given for its input `input` on its latest pass, when it has run.
    pub(crate) fn last_given(&self, instance: &str, input: &str) -> Option<&Context> {
        let pass = self.given.get(instance)?.len().checked_sub(1)?;
        self.given_on(instance, input, pass)
    }

    /// The context `instance` was given for its input `input` on its pass `pass`, once it has run
    /// it: of an input it takes part by part, the whole list.
    fn given_on(&self, instance: &str, input: &str, pass: usize) -> Option<&Context> {
        let given = self.given.get(instance)?.get(pass)?;
        given
            .iter()
            .find(|(parameter, _)| parameter == input)
            .map(|(_, context)| context)
    }

    /// What a binding naming `source` carries of its pass `pass`: what it was given for `input`
    /// where the binding names one, and otherwise what it made for the readers of `ending`.
    // @An input of an instance carried on the pass its output would be,IMPL_SCHEDULER_INPUT_CARRIED,impl,[CREQ_SCHEDULER_GIVES_AN_INPUT, CREQ_RUN_WALKS_ROUTED],[DEC_INPUT_OF_ANY_STEP, DEC_INPUT_TAKEN_BY_PARTS_IS_ITS_LIST]
    fn carried_from(
        &self,
        source: &str,
        input: Option<&str>,
        ending: Option<&str>,
        pass: usize,
    ) -> Option<&Context> {
        match input {
            Some(input) => self.given_on(source, input, pass),
            None => self.made_at(source, ending, pass),
        }
    }

    /// What `instance` made on its latest pass at its ending `ending`, at `at` among its node
    /// type's, when it reached it there, or went through a list that goes on at it.
    // @An ending passed on given what its instance made there,IMPL_SCHEDULER_LATEST_AT,impl,[CREQ_SCHEDULER_GIVES_ENDINGS_GONE_ON],[DEC_LIST_GONE_THROUGH_ENDS_TOGETHER]
    pub(crate) fn latest_at(&self, instance: &str, ending: &str, at: usize) -> Option<&Context> {
        let pass = self.outputs.get(instance)?.len().checked_sub(1)?;
        let reached = self.position_gone_on(instance, ending).map_or(at, |_| 0);
        (self.last_taken(instance) == Some(reached))
            .then(|| self.made_at(instance, Some(ending), pass))
            .flatten()
    }

    /// The position of `ending` among those of `instance`'s node type, where its list goes on at
    /// it; `None` for any other.
    fn position_gone_on(&self, instance: &str, ending: &str) -> Option<usize> {
        let named = self.goes_on.get(instance)?;
        let found = named.iter().find(|(_, name)| name == ending);
        found.map(|(at, _)| *at)
    }

    /// The branch `instance` took on its latest pass, when it took one.
    pub(crate) fn last_taken(&self, instance: &str) -> Option<usize> {
        self.routes.get(instance)?.last().copied().flatten()
    }

    /// Whether `instance` has had an activation of its own accepted.
    pub(crate) fn has_run(&self, instance: &str) -> bool {
        self.activated.contains(instance)
    }

    /// How many passes `instance` has run: its outputs, or for a router, which makes none, the
    /// branches it took; for an instance declaring its failure, which holds both, either.
    fn runs(&self, instance: &str) -> usize {
        self.outputs
            .get(instance)
            .map_or(0, Vec::len)
            .max(self.routes.get(instance).map_or(0, Vec::len))
    }

    /// Keep the pass of its loop the pass `instance` is ending was, before what it made is kept.
    fn ran(&mut self, instance: &str) {
        let on = self
            .next_pass(instance)
            .unwrap_or_else(|| self.runs(instance));
        if let Of::Loop(place) = self.clocks.of(instance).of {
            let reached = self.reached.entry(place).or_default();
            *reached = on.max(*reached);
        }
        self.ran_on.entry(instance.to_owned()).or_default().push(on);
    }

    /// The pass of its loop `instance` runs next, 0 on the run's one pass: the first after those it
    /// has run on which its routers took the routes to it. `None` where there is no such pass,
    /// or none can be told yet.
    // @An instance's next pass the next its routes lead to,IMPL_SCHEDULER_NEXT_PASS,impl,[CREQ_SCHEDULER_GIVES_ONE_PASS, CREQ_SCHEDULER_GIVES_WHICHEVER],[DEC_PASSES_ARE_A_LOOPS_ROUTES]
    fn next_pass(&self, instance: &str) -> Option<usize> {
        let Clock { of, taken, .. } = self.clocks.of(instance);
        let last = self.ran_on.get(instance).and_then(|ran| ran.last());
        match of {
            Of::Never => None,
            Of::Run => last.is_none().then_some(0),
            Of::Loop(_) => self.pass_from(taken, last.map_or(0, |last| last + 1)),
        }
    }

    /// The first pass, `from` on, on which the routers of `taken` took one of its routes, or `None`
    /// while it cannot be told yet.
    fn pass_from(&self, taken: Taken, from: usize) -> Option<usize> {
        if taken == NONE {
            return None;
        }
        let mut pass = from;
        loop {
            match self.took(taken, pass) {
                Some(true) => return Some(pass),
                Some(false) => pass += 1,
                None => return None,
            }
        }
    }

    /// Whether the routes taken on pass `pass` of the loop the routers of `taken` are on are among
    /// them, or `None` while it cannot be told yet.
    fn took(&self, taken: Taken, pass: usize) -> Option<bool> {
        self.clocks.holds(taken, |router| self.went(router, pass))
    }

    /// What `router` did on pass `pass` of its loop.
    fn went(&self, router: &str, pass: usize) -> Went {
        let ran = self.ran_on.get(router).map_or(&[][..], Vec::as_slice);
        let at = ran.binary_search(&pass).ok();
        let routes = self.routes.get(router);
        match at.zip(routes).and_then(|(at, routes)| routes.get(at)) {
            Some(Some(branch)) => Went::Branch(*branch),
            Some(None) => Went::Nowhere,
            None => Went::Unknown,
        }
    }

    /// What `router` did last: on the run's one pass, or on its loop's last once that has ended.
    fn went_last(&self, router: &str) -> Went {
        self.pass_of(self.clocks.of(router).of, Of::Run, 0)
            .map_or(Went::Unknown, |pass| self.went(router, pass))
    }

    /// The last pass of the loop at `place`, once it has ended: the last anything on it has run,
    /// once the routes taken on it are none of those going back round.
    // @A loop's last pass told by the routes taken on it,IMPL_SCHEDULER_LAST_PASS,impl,[CREQ_SCHEDULER_READS_ENDED_LOOP],[DEC_LOOP_EXIT_COMES_ONCE]
    fn last_pass(&self, place: usize) -> Option<usize> {
        let back = self.clocks.follows(place);
        let reached = *self.reached.get(&place)?;
        let ended = back.of == Of::Loop(place) && self.took(back.taken, reached) == Some(false);
        ended.then_some(reached)
    }

    /// The pass of `source` that a reader on pass `pass` of `of` is given: the same of its own
    /// passes, the run's one, and the last of a loop it is off, once that has ended.
    // @A pass found on the passes enclosing it,IMPL_SCHEDULER_ENCLOSING_PASS,impl,[CREQ_SCHEDULER_READS_ENCLOSING_PASS, CREQ_SCHEDULER_READS_ENDED_LOOP],[DEC_PASS_CLOCKS, DEC_LOOP_EXIT_COMES_ONCE]
    fn pass_of(&self, source: Of, of: Of, pass: usize) -> Option<usize> {
        match source {
            Of::Never => None,
            Of::Run => Some(0),
            Of::Loop(_) if source == of => Some(pass),
            Of::Loop(place) => self.last_pass(place),
        }
    }

    /// Which of its own passes `source` was made on, on the pass a reader on pass `pass` of `of` is
    /// given, once it has been: for an instance that routes, taking a branch the source is on.
    fn made_on(&self, source: &Source, of: Of, pass: usize) -> Option<usize> {
        let pass = self.pass_of(source.clock.of, of, pass)?;
        let at = self
            .ran_on
            .get(&source.instance)?
            .binary_search(&pass)
            .ok()?;
        if let Some(branches) = &source.branches {
            let took = (*self.routes.get(&source.instance)?.get(at)?)?;
            if !branches.contains(&took) {
                return None;
            }
        }
        Some(at)
    }

    /// The output `instance` made on its pass `pass`, once it has.
    fn made(&self, instance: &str, pass: usize) -> Option<&Context> {
        self.outputs.get(instance)?.get(pass)
    }

    /// What `instance` made on its pass `pass` for the readers of `ending`: where its list goes on
    /// at it, the parts that ended there, and its output otherwise.
    // @A reader of an ending gone on at given the parts that ended there,IMPL_SCHEDULER_MADE_AT,impl,[CREQ_SCHEDULER_GIVES_ENDINGS_GONE_ON],[DEC_LIST_GONE_THROUGH_ENDS_TOGETHER]
    fn made_at(&self, instance: &str, ending: Option<&str>, pass: usize) -> Option<&Context> {
        let gone_on = ending.and_then(|ending| self.position_gone_on(instance, ending));
        let Some(at) = gone_on else {
            return self.made(instance, pass);
        };
        let made = self.gone_on.get(&(instance.to_owned(), pass))?;
        let found = made.iter().find(|(own, _)| *own == at);
        found.map(|(_, context)| context)
    }

    /// Something once the order of `instance` after `source` is kept for its pass `pass`, and
    /// `None` while it is not: `source` has made the pass paired with it, or for a router or an
    /// instance declaring its failure, has taken a branch naming `instance` on that pass.
    // @An order kept once its instance has made the pass paired with it,IMPL_SCHEDULER_ORDER_KEPT,impl,[CREQ_SCHEDULER_WAITS_FOR_ORDERS],[DEC_ORDER_WAITS_AS_A_BINDING, DEC_PASS_CLOCKS]
    fn kept(&self, instance: &NodeInstance, source: &str, pass: usize) -> Option<()> {
        if let Some(rounds) = self.off_rounds(&instance.name, source) {
            return (self.ended(rounds) && self.latest(source).is_some()).then_some(());
        }
        let edge = self.clocks.order(&instance.name, source)?;
        let of = self.clocks.of(&instance.name).of;
        edge.sources
            .iter()
            .find_map(|source| self.made_on(source, of, pass))
            .map(|_| ())
    }

    /// The context `binding` gives `instance` on pass `pass` of its loop, or `None` while it has none:
    /// the one made on that pass of what it carries, or on the pass enclosing it, its declared
    /// first on pass 0 when it declares one, and of the one source made when it names several.
    // @A binding's context of the activation's own pass,IMPL_SCHEDULER_ONE_PASS,impl,[CREQ_SCHEDULER_GIVES_ONE_PASS, CREQ_SCHEDULER_GIVES_FIRST],[DEC_PASS_CLOCKS, DEC_FIRST_CONTEXT_DECLARED]
    fn input(&self, instance: &NodeInstance, binding: &Binding, pass: usize) -> Option<&Context> {
        let edge = self.clocks.edge(&instance.name, &binding.parameter)?;
        let mut of = self.clocks.of(&instance.name).of;
        let mut on = pass;
        let named = || (instance.name.clone(), binding.parameter.clone());
        if let Some(started) = edge.starts {
            let Some(before) = self.pass_of(started, of, pass)?.checked_sub(1) else {
                return self.firsts.get(&named());
            };
            (of, on) = self.followed(started, before)?;
        }
        if let Some(carried) = self.carried(instance, binding, edge, of, on) {
            return Some(carried);
        }
        // @What is read otherwise given once the routes make nothing for the pass,IMPL_SCHEDULER_OTHERWISE,impl,[CREQ_SCHEDULER_GIVES_OTHERWISE],[DEC_OTHERWISE_DECLARED_ON_THE_BINDING]
        let passed_over = binding.otherwise.is_some()
            && edge
                .sources
                .iter()
                .all(|source| self.not_made(source, of, on))
            && (edge.starts.is_none() || self.goes_round(instance, edge.starts, of, on));
        passed_over.then(|| self.otherwise.get(&named())).flatten()
    }

    /// Whether a binding of `instance` whose first context is that of the passes `starts` carries
    /// something for the one following pass `on` of `of`: the instance has such a pass.
    fn goes_round(&self, instance: &NodeInstance, starts: Option<Of>, of: Of, on: usize) -> bool {
        instance.bindings.iter().any(|binding| {
            self.clocks
                .edge(&instance.name, &binding.parameter)
                .filter(|edge| edge.starts == starts)
                .is_some_and(|edge| self.carried(instance, binding, edge, of, on).is_some())
        })
    }

    /// Whose pass, and which, the pass numbered `before` from 0 of those the passes `started` each
    /// follow is, or `None` while it cannot be told yet.
    fn followed(&self, started: Of, before: usize) -> Option<(Of, usize)> {
        let Of::Loop(place) = started else {
            return None;
        };
        let after = self.clocks.follows(place);
        match after.of {
            Of::Never => None,
            Of::Run => (before == 0).then_some((Of::Run, 0)),
            Of::Loop(_) if after.of == started => Some((started, before)),
            Of::Loop(_) => {
                let mut from = 0;
                for _ in 0..before {
                    from = self.pass_from(after.taken, from)? + 1;
                }
                Some((after.of, self.pass_from(after.taken, from)?))
            }
        }
    }

    /// Whether the routes taken settle that `source` makes nothing a reader on pass `pass` of `of`
    /// would be given: not on that pass, or not in this run.
    fn not_made(&self, source: &Source, of: Of, pass: usize) -> bool {
        let Clock {
            of: made_on,
            taken,
            once,
        } = source.clock;
        let never = self.clocks.holds(once, |router| self.went_last(router)) == Some(false);
        never
            || matches!(made_on, Of::Loop(_))
                && self
                    .pass_of(made_on, of, pass)
                    .is_some_and(|pass| self.took(taken, pass) == Some(false))
    }

    /// The context the one source of `binding` that is made gives a reader on pass `pass` of
    /// `of`, or `None` while none is.
    // @The one source made on a pass found among a binding's,IMPL_SCHEDULER_WHICHEVER,impl,[CREQ_SCHEDULER_GIVES_WHICHEVER],[DEC_ALTERNATIVES_WHERE_THE_RUN_GOES_ON]
    fn carried(
        &self,
        instance: &NodeInstance,
        binding: &Binding,
        edge: &Edge,
        of: Of,
        pass: usize,
    ) -> Option<&Context> {
        let named = binding.sources();
        edge.sources
            .iter()
            .zip(named)
            .find_map(|(source, (_, input, _, ending))| {
                // @What reads rounds from off their cycle given its source's last output once ended,IMPL_SCHEDULER_ROUNDS_READ_ONCE,impl,[CREQ_SCHEDULER_READS_ROUNDS_ONCE_ENDED],[DEC_ROUNDS_READ_ONCE_ENDED]
                if let Some(rounds) = self.off_rounds(&instance.name, &source.instance) {
                    let last = self.outputs.get(&source.instance)?.len().checked_sub(1)?;
                    return self
                        .ended(rounds)
                        .then(|| self.carried_from(&source.instance, input, ending, last))
                        .flatten();
                }
                let at = self.made_on(source, of, pass)?;
                self.carried_from(&source.instance, input, ending, at)
            })
    }
}

/// One node about to run: which instance it is for, the node type it performs,
/// the context for each parameter it is given, and the context type it is
/// declared to produce - and, for a node type a model called, which call it
/// performs. Held by value, and told apart by instance and call rather than by
/// an identifier of its own.
// @An activation told apart by instance and call,TRACE_SCHEDULER_ACTIVATION,trace,[],[DEC_RUN_IS_DRIVEN, DEC_PASS_CLOCKS, DEC_CALL_IS_AN_ACTIVATION]
#[derive(Clone, Debug)]
pub struct Activation {
    pub(crate) instance: String,
    pub(crate) node_type: String,
    pub(crate) call: Option<String>,
    pub(crate) by_script: bool,
    pub(crate) inputs: Vec<(String, Context)>,
    /// The parameter it is given one part of a list for, with that whole list.
    pub(crate) list: Option<(String, Context)>,
    pub(crate) output: Option<ContextType>,
    pub(crate) number: usize,
}

impl Activation {
    /// The count of activations the run had spent once it offered this one,
    /// this one included: 1 for the first it offers. An activation offered
    /// again is the same one, with the same number.
    // @Each activation numbered by what its run had spent,IMPL_SCHEDULER_ACTIVATION_NUMBER,impl,[CREQ_RUN_NUMBERS_ACTIVATIONS],[DEC_INVOKED_RECORD_BESIDE_ITS_STEP]
    pub fn number(&self) -> usize {
        self.number
    }

    /// The instance this activation is for: the one activated, or for a call,
    /// the one whose model made it.
    pub fn instance(&self) -> &str {
        &self.instance
    }

    /// The node type this activation performs: the instance's own, or for a
    /// call, the node type called.
    pub fn node_type(&self) -> &str {
        &self.node_type
    }

    /// The identifier of the call this activation performs, as the provider
    /// issued it, or `None` for an instance's own activation.
    pub fn call(&self) -> Option<&str> {
        self.call.as_deref()
    }

    /// Whether this activation performs a call the instance's script made itself, which reaches
    /// one of its node type's endings as an instance's own does.
    // @A call told as the script's or the model's,TRACE_SCHEDULER_BY_SCRIPT,trace,[],[DEC_SCRIPT_CALL_IS_AN_ACTIVATION]
    pub fn called_by_script(&self) -> bool {
        self.by_script
    }

    /// One context per parameter the instance's node type declares, each named
    /// by that parameter, in the order its node type declares them, then one per
    /// global it reads, named by the global's type.
    // @Inputs in declared order,TRACE_SCHEDULER_INPUTS,trace,[],[DEC_EVERY_INPUT_REQUIRED]
    pub fn inputs(&self) -> &[(String, Context)] {
        &self.inputs
    }

    /// Its inputs, with the whole list in place of the one part of it given.
    // @A list taken part by part held whole for its readers,IMPL_SCHEDULER_WHOLE_LIST,impl,[CREQ_SCHEDULER_GIVES_THE_WHOLE_LIST],[DEC_INPUT_TAKEN_BY_PARTS_IS_ITS_LIST]
    fn whole(&self) -> Vec<(String, Context)> {
        let mut inputs = self.inputs.clone();
        if let Some((parameter, list)) = &self.list {
            let given = inputs.iter_mut().filter(|(own, _)| own == parameter);
            given.for_each(|(_, context)| *context = list.clone());
        }
        inputs
    }

    /// The context type the activation's node type declares for its one output,
    /// which is the type the run accepts an output of - or `None` for a
    /// router's, which produces no context.
    pub fn output(&self) -> Option<&ContextType> {
        self.output.as_ref()
    }
}

/// The next instance that may activate, or `None` when none may, found by
/// asking every instance. Of several offerable instances, the first in the
/// definition's order is returned.
// @Nothing may activate,IMPL_SCHEDULER_NONE_READY,impl,[CREQ_SCHEDULER_NONE_READY]
pub(crate) fn next_activation(
    definition: &WorkflowDefinition,
    arguments: &Arguments,
    passes: &Passes,
) -> Option<Activation> {
    definition
        .instances
        .iter()
        .find_map(|instance| activation_for(definition, arguments, passes, instance))
}

/// The run's one context of `global`, or `None` while it is not there: the output of the instance
/// the workflow names for it, on that instance's one pass, or the argument given for it.
// @A global's one context from its instance or an argument,IMPL_SCHEDULER_GLOBAL,impl,[CREQ_SCHEDULER_GIVES_GLOBALS],[DEC_GLOBAL_FROM_AN_INSTANCE_OR_AN_ARGUMENT, DEC_GLOBAL_ONE_CONTEXT_A_RUN]
pub(crate) fn given_global<'c>(
    definition: &WorkflowDefinition,
    arguments: &'c Arguments,
    passes: &'c Passes,
    global: &ContextType,
) -> Option<&'c Context> {
    match definition.supplier_of(global) {
        Some(supplier) => passes.made(supplier, 0),
        None => arguments.global(global),
    }
}

/// The activation `instance` may have now, or `None`: for its next pass once each parameter its
/// node type declares has a context of that pass, each order it has is kept and each global it
/// reads is there; never for an instance on no pass, once on the run's one pass.
// @Readiness and the activation it carries,IMPL_SCHEDULER_READY,impl,[CREQ_SCHEDULER_READY_WHEN_BOUND, CREQ_SCHEDULER_ACTIVATION_CARRIES, CREQ_SCHEDULER_OFFERS_AGAIN, CREQ_SCHEDULER_WAITS_FOR_ORDERS],[DEC_EVERY_INPUT_REQUIRED, DEC_SIGNATURE_WITH_ENDINGS, DEC_PASS_CLOCKS, DEC_ORDER_WAITS_AS_A_BINDING]
pub(crate) fn activation_for(
    definition: &WorkflowDefinition,
    arguments: &Arguments,
    passes: &Passes,
    instance: &NodeInstance,
) -> Option<Activation> {
    let declared = definition
        .node_types
        .iter()
        .find(|declared| declared.name == instance.node_type)?;
    let pass = passes.next_pass(&instance.name)?;
    if passes.past_the_rounds(&instance.name, pass) {
        return None;
    }

    let mut inputs = Vec::new();
    for parameter in &declared.required {
        let context = match instance.wired(&parameter.name) {
            Some(binding) => passes.input(instance, binding, pass)?,
            None => arguments.context_for(&instance.name, &parameter.name)?,
        };
        inputs.push((parameter.name.clone(), context.clone()));
    }
    for after in &instance.after {
        passes.kept(instance, &after.instance, pass)?;
    }
    // @Every global read waited for and the node type's own given,IMPL_SCHEDULER_GLOBALS_GIVEN,impl,[CREQ_SCHEDULER_GIVES_GLOBALS, CREQ_SCHEDULER_WAITS_FOR_GLOBALS],[DEC_GLOBAL_WAITED_FOR, DEC_GLOBAL_GIVEN_AS_AN_INPUT]
    for global in definition.globals_read_by(instance) {
        let context = given_global(definition, arguments, passes, global)?;
        if declared.globals.contains(global) {
            inputs.push((global.as_str().to_owned(), context.clone()));
        }
    }

    // @The part of the next part's pass given for a binding taken part by part,IMPL_SCHEDULER_EACH_PART,impl,[CREQ_SCHEDULER_GIVES_EACH_PART, CREQ_SCHEDULER_GIVES_ARGUMENT_PARTS],[DEC_EACH_PART_ON_A_PASS]
    let mut list = None;
    if let Some(each) = passes.each.get(&instance.name) {
        let done = passes.items.get(&instance.name).map_or(0, Vec::len);
        let (_, given) = inputs.iter_mut().find(|(parameter, _)| parameter == each)?;
        let part = passes.taken(&instance.name, given).get(done)?.clone();
        list = Some((each.clone(), std::mem::replace(given, part)));
    }

    Some(Activation {
        instance: instance.name.clone(),
        node_type: declared.name.clone(),
        call: None,
        by_script: false,
        inputs,
        list,
        output: declared.output().cloned(),
        number: 0,
    })
}

/// The first gathering due, in the definition's order: an instance taken part by part whose list
/// of its next pass has an output for each part, whose orders are kept for that pass and whose
/// globals are there, not gathered since an output or a route was last accepted.
// @A gathering due once every part has its output,IMPL_SCHEDULER_GATHERING_DUE,impl,[CREQ_RUN_GATHERS, CREQ_RUN_NO_GATHERING_WITHOUT_PROGRESS, CREQ_SCHEDULER_WAITS_FOR_ORDERS],[DEC_EACH_PART_ON_A_PASS, DEC_GATHERED_WITH_THE_LIST_SEPARATOR, DEC_NO_GATHERING_WITHOUT_PROGRESS, DEC_ORDER_WAITS_AS_A_BINDING]
pub(crate) fn next_gathering(
    definition: &WorkflowDefinition,
    arguments: &Arguments,
    passes: &Passes,
) -> Option<Gathering> {
    if passes.each.is_empty() {
        return None;
    }
    definition.instances.iter().find_map(|instance| {
        let each = passes.each.get(&instance.name)?;
        if passes.gathered_since.contains(&instance.name) {
            return None;
        }
        let declared = definition
            .node_types
            .iter()
            .find(|declared| declared.name == instance.node_type)?;
        let pass = passes.next_pass(&instance.name)?;
        if passes.past_the_rounds(&instance.name, pass) {
            return None;
        }
        let mut given = Vec::new();
        for parameter in &declared.required {
            let context = match instance.wired(&parameter.name) {
                Some(binding) => passes.input(instance, binding, pass)?,
                None => arguments.context_for(&instance.name, &parameter.name)?,
            };
            given.push((parameter.name.as_str(), context));
        }
        let (_, list) = *given.iter().find(|(parameter, _)| parameter == each)?;
        for after in &instance.after {
            passes.kept(instance, &after.instance, pass)?;
        }
        // @An empty list gathered once the globals its instance reads are there,IMPL_SCHEDULER_GATHERING_GLOBALS,impl,[CREQ_SCHEDULER_WAITS_FOR_GLOBALS],[DEC_GLOBAL_WAITED_FOR]
        for global in definition.globals_read_by(instance) {
            given_global(definition, arguments, passes, global)?;
        }
        let parts = passes
            .items
            .get(&instance.name)
            .cloned()
            .unwrap_or_default();
        let taken = passes.taken(&instance.name, list).len();
        if parts.len() < taken {
            return None;
        }
        let of = list.parts().len();
        // @Every part of every round so far gathered,IMPL_SCHEDULER_ROUNDS_SO_FAR,impl,[CREQ_SCHEDULER_GIVES_EVERY_ROUND],[DEC_ROUNDS_GIVE_EVERY_PART_SO_FAR]
        let parts: Vec<(usize, Context)> = match passes.so_far.get(&instance.name) {
            Some(earlier) => earlier.iter().cloned().chain(parts).collect(),
            None => parts,
        };
        // @The parts of a list gone through apart by the ending each reached,IMPL_SCHEDULER_PARTS_APART,impl,[CREQ_SCHEDULER_LIST_GOES_ON],[DEC_LIST_GONE_THROUGH_ENDS_TOGETHER]
        let ended_at = |at: usize| -> Vec<Context> {
            let there = parts.iter().filter(|(own, _)| *own == at);
            there.map(|(_, part)| part.clone()).collect()
        };
        let goes_on = passes.goes_on.get(&instance.name).into_iter().flatten();
        Some(Gathering {
            instance: instance.name.clone(),
            parts: ended_at(0),
            short: (taken < of).then_some((taken, of)),
            going_on: goes_on
                .map(|(at, name)| (name.clone(), ended_at(*at)))
                .collect(),
            separator: list.separator().unwrap_or_default().to_owned(),
            output: declared.output()?.clone(),
            given: given
                .iter()
                .filter(|_| passes.handing_on.contains(&instance.name))
                .map(|&(parameter, context)| (parameter.to_owned(), context.clone()))
                .collect(),
        })
    })
}

#[cfg(test)]
use crate::IdSource;
#[cfg(test)]
use crate::wiring::any_definition;
#[cfg(test)]
use crate::workflow::{context_type, definition, instance, node_type, supplying};
#[cfg(test)]
use proptest::prelude::*;

/// A context of `type_name`, from a source the caller keeps.
#[cfg(test)]
fn ctx(source: &mut IdSource, type_name: &str) -> Context {
    Context::text(source, context_type(type_name), "x").expect("a fresh source issues")
}

/// What each instance has produced, by name.
#[cfg(test)]
type Produced = HashMap<String, Context>;

#[cfg(test)]
impl Passes {
    /// `output` as the next pass of `instance`, which does not route.
    fn walked(&mut self, instance: &str, output: &Context) {
        self.ran(instance);
        self.outputs
            .entry(instance.to_owned())
            .or_default()
            .push(output.clone());
    }
}

/// The passes of a run of `workflow` given no argument, in which each instance
/// `produced` names has produced its context once, in the definition's order.
#[cfg(test)]
fn passes_of(workflow: &WorkflowDefinition, produced: &Produced) -> Passes {
    let mut passes = Passes::new(workflow, HashMap::new());
    for node in &workflow.instances {
        if let Some(output) = produced.get(&node.name) {
            passes.walked(&node.name, output);
        }
    }
    passes
}

/// What `names` have produced, a fresh context of `type_name` each.
#[cfg(test)]
fn produced_by(source: &mut IdSource, names: &[&str], type_name: &str) -> Produced {
    let mut produced = Produced::new();
    for &name in names {
        produced.insert(name.to_owned(), ctx(source, type_name));
    }
    produced
}

/// Whether every edge of `workflow` is one edge: no two instances share a name,
/// and no instance binds a parameter twice. A run refuses a definition in which
/// either happens.
#[cfg(test)]
fn each_edge_once(workflow: &WorkflowDefinition) -> bool {
    let unique = |mut names: Vec<&str>| {
        names.sort_unstable();
        let count = names.len();
        names.dedup();
        names.len() == count
    };
    unique(
        workflow
            .instances
            .iter()
            .map(|node| node.name.as_str())
            .collect(),
    ) && workflow
        .instances
        .iter()
        .all(|node| unique(node.bindings.iter().map(|b| b.parameter.as_str()).collect()))
}

/// The parameter names an activation carries, in the order it carries them.
#[cfg(test)]
fn given(activation: &Activation) -> Vec<&str> {
    activation
        .inputs()
        .iter()
        .map(|(parameter, _)| parameter.as_str())
        .collect()
}

/// What every activation was given, over a whole sequence of them driven to
/// quiescence, as sorted text.
#[cfg(test)]
fn answers(workflow: &WorkflowDefinition) -> Vec<String> {
    let mut source = IdSource::new();
    let arguments = Arguments::new();
    let mut passes = Passes::new(workflow, HashMap::new());
    let mut answers = Vec::new();

    while let Some(activation) = next_activation(workflow, &arguments, &passes) {
        assert!(
            answers.len() < 1000,
            "a definition with no arguments never repeats"
        );
        answers.push(format!(
            "{}|{}",
            activation.instance(),
            given(&activation).join(",")
        ));
        let context = ctx(&mut source, "note");
        passes.produced(&activation, &context);
    }

    answers.sort();
    answers
}

#[cfg(test)]
#[test]
fn every_input_is_awaited() {
    let mut source = IdSource::new();
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Sink", &[("must", "note"), ("may", "note")], "note"),
    ];
    let instances = vec![
        instance("a", "Src", &[]),
        instance("b", "Src", &[]),
        instance("sink", "Sink", &[("must", "a"), ("may", "b")]),
    ];
    let workflow = definition(types, instances, &["sink"]);
    let arguments = Arguments::new();
    let sink = &workflow.instances[2];

    // The first parameter has arrived and the second has not, so it is
    // waited for.
    let mut produced = produced_by(&mut source, &["a"], "note");
    assert!(
        activation_for(
            &workflow,
            &arguments,
            &passes_of(&workflow, &produced),
            sink
        )
        .is_none()
    );

    // Once it arrives the instance is offered, and the waiting was for
    // something: both contexts are carried, in declared order.
    let may = ctx(&mut source, "note");
    let may_id = may.id();
    produced.insert("b".to_owned(), may);
    let activation = activation_for(
        &workflow,
        &arguments,
        &passes_of(&workflow, &produced),
        sink,
    )
    .expect("everything bound is there");
    assert_eq!(given(&activation), ["must", "may"]);
    assert_eq!(activation.inputs()[1].1.id(), may_id);
}

#[cfg(test)]
#[test]
fn unbound_parameter_never_ready() {
    let mut source = IdSource::new();
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Sink", &[("must", "note"), ("may", "note")], "note"),
        node_type("Bound", &[("must", "note")], "note"),
    ];
    let instances = vec![
        instance("a", "Src", &[]),
        instance("sink", "Sink", &[("must", "a")]),
        instance("bound", "Bound", &[("must", "a")]),
    ];
    let workflow = definition(types, instances, &["sink"]);
    let produced = produced_by(&mut source, &["a"], "note");

    // Every binding it has holds a context, and one parameter it declares has
    // none: it is never offered.
    assert!(
        activation_for(
            &workflow,
            &Arguments::new(),
            &passes_of(&workflow, &produced),
            &workflow.instances[1]
        )
        .is_none()
    );
    // The control: bound in full, the same source is enough.
    let activation = activation_for(
        &workflow,
        &Arguments::new(),
        &passes_of(&workflow, &produced),
        &workflow.instances[2],
    )
    .expect("every parameter bound and filled");
    assert_eq!(given(&activation), ["must"]);
}

#[cfg(test)]
#[test]
fn input_is_ready_at_once() {
    let mut source = IdSource::new();
    let types = vec![node_type("Given", &[("seed", "note")], "note")];
    let instances = vec![instance("e", "Given", &[])];
    let workflow = definition(types, instances, &["e"]);

    let seed = ctx(&mut source, "note");
    let seed_id = seed.id();
    let arguments = Arguments::new().supply("e", "seed", seed);

    let activation = next_activation(
        &workflow,
        &arguments,
        &Passes::new(&workflow, HashMap::new()),
    )
    .expect("an instance given its inputs is ready before anything has run");
    assert_eq!(activation.instance(), "e");
    assert_eq!(given(&activation), ["seed"]);
    assert_eq!(activation.inputs()[0].1.id(), seed_id);
}

#[cfg(test)]
#[test]
fn unresolved_source_never_ready() {
    let mut source = IdSource::new();
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Sink", &[("must", "note")], "note"),
    ];
    let instances = vec![
        instance("a", "Src", &[]),
        instance("sink", "Sink", &[("must", "ghost")]),
    ];
    let workflow = definition(types, instances, &["sink"]);

    // Everything else has produced, so the only thing left is the instance
    // bound to a name that resolves to nothing.
    let produced = produced_by(&mut source, &["a"], "note");
    assert!(
        next_activation(
            &workflow,
            &Arguments::new(),
            &passes_of(&workflow, &produced)
        )
        .is_none()
    );
}

#[cfg(test)]
#[test]
fn produced_instance_not_offered() {
    let mut source = IdSource::new();
    let types = vec![node_type("Src", &[], "note")];
    let instances = vec![instance("a", "Src", &[])];
    let workflow = definition(types, instances, &["a"]);
    let arguments = Arguments::new();

    // An instance with nothing to wait for is offered.
    assert!(
        next_activation(
            &workflow,
            &arguments,
            &passes_of(&workflow, &Produced::new())
        )
        .is_some()
    );

    // Having produced, it is not offered again, and with nothing else to offer
    // the scheduler says so rather than cycling over it for ever.
    let produced = produced_by(&mut source, &["a"], "note");
    assert!(next_activation(&workflow, &arguments, &passes_of(&workflow, &produced)).is_none());
}

#[cfg(test)]
#[test]
fn inputs_in_declared_order() {
    let mut source = IdSource::new();
    // Declared order is neither alphabetical nor the order the definition binds
    // them in, so three readings that agree on a careless example disagree here.
    let types = vec![
        node_type("Src", &[], "note"),
        node_type(
            "Sink",
            &[("zebra", "note"), ("alpha", "note"), ("middle", "note")],
            "note",
        ),
    ];
    let instances = vec![
        instance("p", "Src", &[]),
        instance("q", "Src", &[]),
        instance("r", "Src", &[]),
        instance(
            "sink",
            "Sink",
            &[("middle", "p"), ("zebra", "q"), ("alpha", "r")],
        ),
    ];
    let workflow = definition(types, instances, &["sink"]);
    let produced = produced_by(&mut source, &["p", "q", "r"], "note");

    let activation = activation_for(
        &workflow,
        &Arguments::new(),
        &passes_of(&workflow, &produced),
        &workflow.instances[3],
    )
    .expect("every parameter is bound and produced");
    assert_eq!(given(&activation), ["zebra", "alpha", "middle"]);
}

#[cfg(test)]
#[test]
fn each_parameter_gets_its_own() {
    let mut source = IdSource::new();
    // Both parameters are declared for one context type, so only the identity of
    // the context catches them being swapped.
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Sink", &[("left", "note"), ("right", "note")], "note"),
    ];
    let instances = vec![
        instance("p", "Src", &[]),
        instance("q", "Src", &[]),
        instance("sink", "Sink", &[("left", "p"), ("right", "q")]),
    ];
    let workflow = definition(types, instances, &["sink"]);
    let produced = produced_by(&mut source, &["p", "q"], "note");
    let (left, right) = (produced["p"].id(), produced["q"].id());

    let activation = activation_for(
        &workflow,
        &Arguments::new(),
        &passes_of(&workflow, &produced),
        &workflow.instances[2],
    )
    .expect("both are there");
    assert_eq!(given(&activation), ["left", "right"]);
    assert_eq!(activation.inputs()[0].1.id(), left);
    assert_eq!(activation.inputs()[1].1.id(), right);
}

#[cfg(test)]
#[test]
fn globals_given_once_there() {
    let mut source = IdSource::new();
    // `issue` is made by an instance written after its reader and `policy` given to the run,
    // and the node type declares them the other way round.
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Read", &[], "issue"),
        node_type("Sink", &[("must", "note")], "note").with_globals(&["policy", "issue"]),
    ];
    let instances = vec![
        instance("sink", "Sink", &[("must", "a")]),
        instance("a", "Src", &[]),
        instance("read", "Read", &[]),
    ];
    let workflow = supplying(
        definition(types, instances, &["sink"]),
        &[("issue", "read")],
    );
    let policy = ctx(&mut source, "policy");
    let arguments = Arguments::new().supply_global(policy.clone());

    // Every parameter is there and the supplier has made nothing: waited for.
    let mut produced = produced_by(&mut source, &["a"], "note");
    let passes = passes_of(&workflow, &produced);
    assert!(offered(&workflow, &arguments, &passes, "sink").is_none());
    let next = next_activation(&workflow, &arguments, &passes).expect("the supplier is ready");
    assert_eq!(next.instance(), "read");

    // Once it has, both are given after the parameter, under their types' names and in the order
    // the node type declares them.
    let issue = ctx(&mut source, "issue");
    produced.insert("read".to_owned(), issue.clone());
    let passes = passes_of(&workflow, &produced);
    let activation = offered(&workflow, &arguments, &passes, "sink").expect("nothing is missing");
    assert_eq!(given(&activation), ["must", "policy", "issue"]);
    assert!(activation.inputs()[1].1.is(&policy));
    assert!(activation.inputs()[2].1.is(&issue));

    // With no argument for the one no instance supplies, it is not offered without it.
    assert!(offered(&workflow, &Arguments::new(), &passes, "sink").is_none());
}

#[cfg(test)]
#[test]
fn called_types_globals_awaited() {
    let mut source = IdSource::new();
    // `asker` may call `lookup`, which reads `issue`; `asker`'s own node type reads nothing.
    let types = vec![
        node_type("Read", &[], "issue"),
        node_type("ask", &[], "note"),
        node_type("lookup", &[("query", "note")], "note").with_globals(&["issue"]),
    ];
    let instances = vec![
        instance("asker", "ask", &[]).with_calls(&["lookup"]),
        instance("read", "Read", &[]),
    ];
    let workflow = supplying(
        definition(types, instances, &["asker"]),
        &[("issue", "read")],
    );
    let arguments = Arguments::new();

    let passes = passes_of(&workflow, &Produced::new());
    assert!(offered(&workflow, &arguments, &passes, "asker").is_none());

    // Offered once it is there, and given nothing it did not declare.
    let passes = passes_of(&workflow, &produced_by(&mut source, &["read"], "issue"));
    let activation = offered(&workflow, &arguments, &passes, "asker").expect("it is there");
    assert_eq!(given(&activation), Vec::<&str>::new());
}

#[cfg(test)]
#[test]
fn partial_inputs_still_quiescent() {
    let mut source = IdSource::new();
    // Three instances in a cycle, each holding one of its two inputs and waiting
    // for the other.
    let types = vec![
        node_type("Given", &[], "note"),
        node_type("Step", &[("held", "note"), ("awaited", "note")], "note"),
    ];
    let instances = vec![
        instance("e", "Given", &[]),
        instance("c1", "Step", &[("held", "e"), ("awaited", "c3")]),
        instance("c2", "Step", &[("held", "e"), ("awaited", "c1")]),
        instance("c3", "Step", &[("held", "e"), ("awaited", "c2")]),
    ];
    let workflow = definition(types, instances, &["c1"]);
    let produced = produced_by(&mut source, &["e"], "note");

    assert!(
        next_activation(
            &workflow,
            &Arguments::new(),
            &passes_of(&workflow, &produced)
        )
        .is_none()
    );
}

/// The activation `name` may have now in `workflow`.
#[cfg(test)]
fn offered(
    workflow: &WorkflowDefinition,
    arguments: &Arguments,
    passes: &Passes,
    name: &str,
) -> Option<Activation> {
    let node = workflow
        .instances
        .iter()
        .find(|node| node.name == name)
        .expect("the instance is in the workflow");
    activation_for(workflow, arguments, passes, node)
}

#[cfg(test)]
#[test]
fn offered_once_per_pass() {
    let mut source = IdSource::new();
    // `x` reads its own output, declaring the first; `c` reads `x` and
    // `v`, which reads nothing and runs once.
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Take", &[("seed", "note")], "note"),
        node_type("Pair", &[("left", "note"), ("right", "note")], "note"),
    ];
    let instances = vec![
        instance("v", "Src", &[]),
        instance("x", "Take", &[("seed", "x")]).first("seed", "x"),
        instance("c", "Pair", &[("left", "v"), ("right", "x")]),
    ];
    let workflow = definition(types, instances, &["c"]);
    let seed = ctx(&mut source, "note");
    let arguments = Arguments::new();
    let firsts = HashMap::from([(("x".to_owned(), "seed".to_owned()), seed.clone())]);
    let mut passes = Passes::new(&workflow, firsts);

    // An instance reading nothing is offered once, and never again.
    let v = offered(&workflow, &arguments, &passes, "v").expect("nothing to wait for");
    let v0 = ctx(&mut source, "note");
    passes.produced(&v, &v0);
    for _ in 0..3 {
        assert!(offered(&workflow, &arguments, &passes, "v").is_none());
    }

    // `x` on its first pass is given its declared first; `c` waits for it.
    assert!(offered(&workflow, &arguments, &passes, "c").is_none());
    let x = offered(&workflow, &arguments, &passes, "x").expect("given its first");
    assert!(x.inputs()[0].1.is(&seed));
    let x0 = ctx(&mut source, "note");
    passes.produced(&x, &x0);

    // `c`'s first pass: then, with nothing of a second pass, not offered
    // however often it is asked.
    let c = offered(&workflow, &arguments, &passes, "c").expect("its first pass");
    assert!(c.inputs()[0].1.is(&v0) && c.inputs()[1].1.is(&x0));
    passes.produced(&c, &ctx(&mut source, "note"));
    for _ in 0..3 {
        assert!(offered(&workflow, &arguments, &passes, "c").is_none());
    }

    // `x`'s second pass is given its first's output, and `c`'s second pass the
    // same `v` and `x`'s second.
    let x = offered(&workflow, &arguments, &passes, "x").expect("its second pass");
    assert!(x.inputs()[0].1.is(&x0));
    let x1 = ctx(&mut source, "note");
    passes.produced(&x, &x1);
    let c = offered(&workflow, &arguments, &passes, "c").expect("its second pass");
    assert!(c.inputs()[0].1.is(&v0) && c.inputs()[1].1.is(&x1));
}

#[cfg(test)]
use crate::clock::{Unpaired, said};

/// `workflow` with the bindings of `given`, each an instance and a parameter,
/// declaring an empty first context.
#[cfg(test)]
fn declaring(workflow: &WorkflowDefinition, given: &[(&str, &str)]) -> WorkflowDefinition {
    let mut declared = workflow.clone();
    for &(instance, parameter) in given {
        let at = declared
            .instances
            .iter()
            .position(|node| node.name == instance)
            .expect("the instance is in the workflow");
        declared.instances[at] = declared.instances[at].clone().first(parameter, "");
    }
    declared
}

/// The instances of `workflow` whose inputs share no pass, with the bindings
/// of `given` declaring their first contexts, each paired with a
/// description of the passes it runs on.
#[cfg(test)]
fn unpaired_of(workflow: &WorkflowDefinition, given: &[(&str, &str)]) -> Vec<Unpaired> {
    Clocks::new(&declaring(workflow, given)).unpaired().to_vec()
}

/// A review loop: `d` reads a brief and what the router `r` sends back, with
/// no first context declared; `r` reads the draft and names `branches`; then
/// whatever `more` adds.
#[cfg(test)]
fn looping(branches: &[(&str, &[&str])], more: Vec<NodeInstance>) -> WorkflowDefinition {
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Draft", &[("brief", "note"), ("feedback", "note")], "note"),
        node_type("Route", &[("draft", "note")], "note").routing(),
        node_type("Take", &[("input", "note")], "note"),
        node_type("Pair", &[("left", "note"), ("right", "note")], "note"),
    ];
    let mut instances = vec![
        instance("b", "Src", &[]),
        instance("d", "Draft", &[("brief", "b")]).taking("feedback", "r", "draft"),
        instance("r", "Route", &[("draft", "d")]).branching(branches),
    ];
    instances.extend(more);
    definition(types, instances, &["b"])
}

#[cfg(test)]
#[test]
fn unpaired_inputs_reported() {
    // Sound, each: a review loop sending the draft on; a node on a branch
    // reading one made on every pass, and one made once; two instances on one
    // branch; an instance in two branches read beside one in one of them; a
    // cycle no router is on, declaring its first context; a loop declaring
    // none, whose instances run on no pass and are reported for nothing.
    let sound = looping(
        &[
            ("back", &["d", "w"]),
            ("both", &["d", "y", "w"]),
            ("on", &["y", "f"]),
        ],
        vec![
            instance("x", "Take", &[("input", "d")]),
            instance("y", "Take", &[]).taking("input", "r", "draft"),
            instance("f", "Take", &[]).taking("input", "r", "draft"),
            instance("w", "Take", &[]).taking("input", "r", "draft"),
            instance("j", "Pair", &[("left", "x"), ("right", "y")]),
            instance("k", "Pair", &[("left", "b"), ("right", "y")]),
            instance("l", "Pair", &[("left", "y"), ("right", "f")]),
            instance("n", "Pair", &[("left", "w"), ("right", "y")]),
            instance("z", "Take", &[("input", "z")]),
        ],
    );
    assert_eq!(
        unpaired_of(&sound, &[("d", "feedback"), ("z", "input")]),
        []
    );
    let declared = declaring(&sound, &[("d", "feedback"), ("z", "input")]);
    let on = |branches: &str| format!("the passes on which 'r' takes {branches}");
    // A branch's node reading one of every pass, and one made once, runs on
    // the branch's passes; two sets of one router's branches, on the passes
    // of the branch both name.
    assert_eq!(said(&declared, "j"), on("'both' or 'on'"));
    assert_eq!(said(&declared, "k"), on("'both' or 'on'"));
    assert_eq!(said(&declared, "l"), on("'on'"));
    let (back, forward) = (on("'back' or 'both'"), on("'both' or 'on'"));
    assert_eq!(said(&declared, "n"), format!("{back} and {forward}"));
    assert_eq!(said(&declared, "z"), "the passes of the cycle through 'z'");
    assert_eq!(said(&sound, "d"), "no pass");
    assert_eq!(said(&sound, "j"), "no pass");
    assert_eq!(unpaired_of(&sound, &[]), []);

    // A node joining two branches of one router.
    let siblings = looping(
        &[("back", &["d"]), ("ya", &["d", "y"]), ("za", &["d", "z"])],
        vec![
            instance("y", "Take", &[]).taking("input", "r", "draft"),
            instance("z", "Take", &[]).taking("input", "r", "draft"),
            instance("j", "Pair", &[("left", "y"), ("right", "z")]),
        ],
    );
    assert_eq!(
        unpaired_of(&siblings, &[("d", "feedback")]),
        [Unpaired {
            instance: "j".to_owned(),
            inputs: vec![
                (
                    "left".to_owned(),
                    "the passes on which 'r' takes 'ya'".to_owned()
                ),
                (
                    "right".to_owned(),
                    "the passes on which 'r' takes 'za'".to_owned()
                ),
            ],
            orders: Vec::new(),
            parted: Some("r".to_owned()),
        }]
    );

    // The loop's drafter, on every pass of the loop, also reading back one made
    // on a branch's passes alone.
    let mut slower = looping(
        &[("back", &["d"]), ("side", &["d", "s"])],
        vec![instance("s", "Take", &[]).taking("input", "r", "draft")],
    );
    slower.node_types.push(node_type(
        "Draft3",
        &[("brief", "note"), ("feedback", "note"), ("aside", "note")],
        "note",
    ));
    // Bound in this order, `feedback` taking the router's input `draft`.
    let mut drafter = instance(
        "d",
        "Draft3",
        &[("brief", "b"), ("feedback", "r"), ("aside", "s")],
    );
    drafter.bindings[1].input = Some("draft".to_owned());
    slower.instances[1] = drafter;
    let found = unpaired_of(&slower, &[("d", "feedback"), ("d", "aside")]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].instance, "d");
    assert_eq!(
        found[0].inputs,
        [
            ("brief".to_owned(), "the run's one pass".to_owned()),
            (
                "feedback".to_owned(),
                "a first context declared, then the passes on which 'r' takes 'back' or 'side'"
                    .to_owned()
            ),
            (
                "aside".to_owned(),
                "a first context declared, then the passes on which 'r' takes 'side'".to_owned()
            ),
        ]
    );
    assert!(
        found[0]
            .to_string()
            .starts_with("the inputs of 'd' come on passes no one of which"),
        "{}",
        found[0]
    );

    // Cycles no router is on: one of two instances, declaring its first context,
    // read by a third, which runs on its passes; and two such cycles, each of
    // one instance, joined, which share none.
    let types = vec![
        node_type("Take", &[("input", "note")], "note"),
        node_type("Pair", &[("left", "note"), ("right", "note")], "note"),
    ];
    let cycle = definition(
        types.clone(),
        vec![
            instance("a", "Take", &[("input", "b")]),
            instance("b", "Take", &[("input", "a")]),
            instance("c", "Pair", &[("left", "a"), ("right", "b")]),
        ],
        &["c"],
    );
    assert_eq!(unpaired_of(&cycle, &[("a", "input")]), []);
    let started = declaring(&cycle, &[("a", "input")]);
    for on_it in ["a", "b", "c"] {
        assert_eq!(said(&started, on_it), "the passes of the cycle through 'a'");
    }
    let two = definition(
        types,
        vec![
            instance("x", "Take", &[("input", "x")]),
            instance("y", "Take", &[("input", "y")]),
            instance("j", "Pair", &[("left", "x"), ("right", "y")]),
        ],
        &["j"],
    );
    assert_eq!(
        unpaired_of(&two, &[("x", "input"), ("y", "input")]),
        [Unpaired {
            instance: "j".to_owned(),
            inputs: vec![
                (
                    "left".to_owned(),
                    "the passes of the cycle through 'x'".to_owned()
                ),
                (
                    "right".to_owned(),
                    "the passes of the cycle through 'y'".to_owned()
                ),
            ],
            orders: Vec::new(),
            parted: None,
        }]
    );
}

/// A loop over passes picked from `item`: each checks, routes on `confirmed` to a
/// fix, and inside that on `made` to a test; `tally` reads the test, or else the
/// input of the router whose branch to it was taken.
#[cfg(test)]
fn nested_only_if() -> WorkflowDefinition {
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Pick", &[("a", "note"), ("b", "note")], "note"),
        node_type("Take", &[("input", "note")], "note"),
        node_type("Route", &[("x", "note")], "note").routing(),
    ];
    let instances = vec![
        instance("item", "Src", &[]),
        instance("pick", "Pick", &[("a", "item")])
            .taking("b", "more", "x")
            .first("b", ""),
        instance("check", "Take", &[("input", "pick")]),
        instance("confirmed", "Route", &[("x", "check")])
            .branching(&[("yes", &["fix"]), ("no", &["tally"])]),
        instance("fix", "Take", &[]).taking("input", "confirmed", "x"),
        instance("made", "Route", &[("x", "fix")])
            .branching(&[("yes", &["test"]), ("no", &["tally"])]),
        instance("test", "Take", &[]).taking("input", "made", "x"),
        instance("tally", "Pick", &[])
            .either(
                "a",
                &[
                    ("test", None),
                    ("made", Some("x")),
                    ("confirmed", Some("x")),
                ],
            )
            .taking("b", "more", "x")
            .first("b", ""),
        instance("more", "Route", &[("x", "tally")])
            .branching(&[("again", &["pick", "tally"]), ("done", &["out"])]),
        instance("out", "Take", &[]).taking("input", "more", "x"),
    ];
    definition(types, instances, &["out"])
}

/// What `tally` of `nested_only_if()`, or of `workflow` built like it, is given
/// as `a` on each pass when `confirmed` and `made` take, pass by pass, `routes`'
/// first branch where true; and what it should be given: the last output made.
#[cfg(test)]
fn tallied(
    workflow: &WorkflowDefinition,
    routes: &[(bool, bool)],
) -> (Vec<crate::ContextId>, Vec<crate::ContextId>) {
    let mut source = IdSource::new();
    let firsts = HashMap::from([
        (
            ("pick".to_owned(), "b".to_owned()),
            ctx(&mut source, "note"),
        ),
        (
            ("tally".to_owned(), "b".to_owned()),
            ctx(&mut source, "note"),
        ),
    ]);
    let mut passes = Passes::new(workflow, firsts);
    let mut made: HashMap<String, Context> = HashMap::new();
    let (mut given, mut expected) = (Vec::new(), Vec::new());
    let mut steps = 0;
    while let Some(activation) = next_activation(workflow, &Arguments::new(), &passes) {
        steps += 1;
        assert!(steps < 200, "a loop of {} passes ends", routes.len());
        let pass = given.len();
        let first = |taken: bool| Some(if taken { 0 } else { 1 });
        match activation.instance() {
            "confirmed" => passes.routed(&activation, first(routes[pass].0)),
            "made" => passes.routed(&activation, first(routes[pass].1)),
            "more" => passes.routed(&activation, first(pass < routes.len())),
            name => {
                if name == "tally" {
                    given.push(activation.inputs()[0].1.id());
                    let from = match routes[pass] {
                        (true, true) => "test",
                        (true, false) => "fix",
                        (false, _) => "check",
                    };
                    expected.push(made[from].id());
                }
                let output = ctx(&mut source, "note");
                passes.produced(&activation, &output);
                made.insert(name.to_owned(), output);
            }
        }
    }
    assert_eq!(given.len(), routes.len(), "one tally a pass");
    (given, expected)
}

#[cfg(test)]
#[test]
fn alternatives_paired() {
    // Three sources under two routers, one inside the other's branch: the
    // binding is on the passes of every one of them, and so is its node and
    // the loop's router reading it.
    let clocks = Clocks::new(&nested_only_if());
    let each_way = "the passes on which 'made' takes 'yes' or the passes on which 'made' takes 'no' or the passes on which 'confirmed' takes 'no'";
    for name in ["tally", "more"] {
        assert_eq!(said(&nested_only_if(), name), each_way);
    }
    assert_eq!(clocks.of("tally"), clocks.of("more"));
    assert_eq!(clocks.unsound(), []);
    assert_eq!(clocks.unpaired(), []);
    // The loop's own router reading the alternatives, on the passes of the
    // router inside the loop on both its branches.
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Pick", &[("a", "note"), ("b", "note")], "note"),
        node_type("Take", &[("input", "note")], "note"),
        node_type("Route", &[("x", "note")], "note").routing(),
    ];
    let around = definition(
        types,
        vec![
            instance("item", "Src", &[]),
            instance("try", "Pick", &[("a", "item")])
                .taking("b", "more", "x")
                .first("b", ""),
            instance("ran", "Route", &[("x", "try")])
                .branching(&[("yes", &["read"]), ("no", &["broke"])]),
            instance("read", "Take", &[]).taking("input", "ran", "x"),
            instance("broke", "Take", &[]).taking("input", "ran", "x"),
            instance("more", "Route", &[])
                .either("x", &[("read", None), ("broke", None)])
                .branching(&[("again", &["try"]), ("done", &["out"])]),
            instance("out", "Take", &[]).taking("input", "more", "x"),
        ],
        &["out"],
    );
    let clocks = Clocks::new(&around);
    assert_eq!(
        said(&around, "more"),
        "the passes on which 'ran' takes 'yes' or the passes on which 'ran' takes 'no'"
    );
    assert_eq!(clocks.unsound(), []);
    assert_eq!(clocks.unpaired(), []);
    // The chain of early endings: the report on each way out.
    let clocks = Clocks::new(&endings());
    assert_eq!(
        said(&endings(), "report"),
        "the passes on which 'a' takes 'stop' or the passes on which 'b' takes 'stop' or the passes on which 'c' takes 'stop' or the passes on which 'c' takes 'ok'"
    );
    assert_eq!(clocks.unsound(), []);
}

/// Three routers each in the previous one's `go` branch, each with a `stop`
/// branch handing its input to `report`, which reads that or `commit`'s output.
#[cfg(test)]
fn endings() -> WorkflowDefinition {
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Take", &[("input", "note")], "note"),
        node_type("Route", &[("x", "note")], "note").routing(),
    ];
    let instances = vec![
        instance("task", "Src", &[]),
        instance("a", "Route", &[("x", "task")])
            .branching(&[("go", &["checks"]), ("stop", &["report"])]),
        instance("checks", "Take", &[]).taking("input", "a", "x"),
        instance("b", "Route", &[("x", "checks")])
            .branching(&[("go", &["change"]), ("stop", &["report"])]),
        instance("change", "Take", &[]).taking("input", "b", "x"),
        instance("c", "Route", &[("x", "change")])
            .branching(&[("ok", &["commit"]), ("stop", &["report"])]),
        instance("commit", "Take", &[]).taking("input", "c", "x"),
        instance("report", "Take", &[]).either(
            "input",
            &[
                ("a", Some("x")),
                ("b", Some("x")),
                ("c", Some("x")),
                ("commit", None),
            ],
        ),
    ];
    definition(types, instances, &["report"])
}

#[cfg(test)]
#[test]
fn endings_meet() {
    // Each way out: the routers before it go on, it stops (or, the last way,
    // commits), and the report is given what that way made.
    let workflow = endings();
    for (out, read) in [(0, "task"), (1, "checks"), (2, "change"), (3, "commit")] {
        let mut source = IdSource::new();
        let mut passes = Passes::new(&workflow, HashMap::new());
        let mut made: HashMap<String, Context> = HashMap::new();
        let mut report = None;
        while let Some(activation) = next_activation(&workflow, &Arguments::new(), &passes) {
            let depth = ["a", "b", "c"]
                .iter()
                .position(|&r| r == activation.instance());
            match depth {
                Some(depth) => passes.routed(&activation, Some(usize::from(depth >= out))),
                None => {
                    if activation.instance() == "report" {
                        report = Some(activation.inputs()[0].1.id());
                    }
                    let output = ctx(&mut source, "note");
                    passes.produced(&activation, &output);
                    made.insert(activation.instance().to_owned(), output);
                }
            }
        }
        assert_eq!(report, Some(made[read].id()), "way out {out}");
    }
}

#[cfg(test)]
proptest! {
    /// On every pass of a loop whose body routes by any sequence, through one
    /// router and one inside its branch, the binding naming three sources is
    /// given the one made on that pass, whatever order the instances are in.
    #[test]
    fn whichever_given(routes in proptest::collection::vec((any::<bool>(), any::<bool>()), 1..7)) {
        let workflow = nested_only_if();
        let (given, expected) = tallied(&workflow, &routes);
        prop_assert_eq!(given, expected);
        let mut reversed = workflow.clone();
        reversed.instances.reverse();
        let (given, expected) = tallied(&reversed, &routes);
        prop_assert_eq!(given, expected);
    }
}

#[cfg(test)]
proptest! {
    /// Permuting the order a definition carries its instances in changes neither
    /// which instances are activated nor what each is given.
    #[test]
    fn inputs_ignore_instance_order(workflow in any_definition()) {
        prop_assume!(each_edge_once(&workflow));

        let first = answers(&workflow);

        let mut reversed = workflow.clone();
        reversed.instances.reverse();
        prop_assert_eq!(&first, &answers(&reversed));

        let mut rotated = workflow.clone();
        if !rotated.instances.is_empty() {
            rotated.instances.rotate_left(1);
        }
        prop_assert_eq!(&first, &answers(&rotated));
    }

    /// Every activation carries one context per parameter its instance binds,
    /// each the output of that binding's source, and one per global its node
    /// type reads, the run's own, with none missing and none added.
    #[test]
    fn activation_is_exactly_its_bindings(workflow in any_definition(), taken in any::<u64>()) {
        prop_assume!(each_edge_once(&workflow));

        let mut source = IdSource::new();
        let mut produced = Produced::new();
        for (position, node) in workflow.instances.iter().enumerate() {
            if taken >> (position % 64) & 1 == 1 {
                produced.insert(node.name.clone(), ctx(&mut source, "note"));
            }
        }
        let policy = ctx(&mut source, "policy");
        let arguments = Arguments::new().supply_global(policy.clone());

        for node in &workflow.instances {
            let Some(activation) = activation_for(&workflow, &arguments, &passes_of(&workflow, &produced), node)
            else {
                continue;
            };
            let declared = workflow
                .node_types
                .iter()
                .find(|declared| declared.name == node.node_type)
                .expect("an instance with no declaration is never offered");

            let globals: Vec<&str> = declared.globals.iter().map(ContextType::as_str).collect();
            let bound = activation.inputs().len() - globals.len();
            prop_assert_eq!(&given(&activation)[bound..], &globals[..]);
            prop_assert!(activation.inputs()[bound..].iter().all(|(_, context)| context.is(&policy)));
            for (parameter, context) in &activation.inputs()[..bound] {
                // Declared by the node type, rather than invented.
                prop_assert!(
                    declared.required.iter().any(|p| &p.name == parameter)
                );
                // The context of the binding's own source, not of another.
                let binding = node.bindings.iter().find(|b| &b.parameter == parameter)
                    .expect("an instance given no argument is given only what it binds");
                prop_assert_eq!(context.id(), produced[&binding.source].id());
            }

            // Every required parameter is there.
            for parameter in &declared.required {
                prop_assert!(activation.inputs().iter().any(|(name, _)| name == &parameter.name));
            }
        }
    }

    /// Quiescence and offering nothing are one answer.
    #[test]
    fn none_ready_only_when_none(workflow in any_definition(), taken in any::<u64>()) {
        let mut source = IdSource::new();
        let mut produced = Produced::new();
        for (position, node) in workflow.instances.iter().enumerate() {
            if taken >> (position % 64) & 1 == 1 {
                produced.insert(node.name.clone(), ctx(&mut source, "note"));
            }
        }
        let arguments = Arguments::new();

        let offered = next_activation(&workflow, &arguments, &passes_of(&workflow, &produced));
        let any_offerable = workflow
            .instances
            .iter()
            .any(|node| activation_for(&workflow, &arguments, &passes_of(&workflow, &produced), node).is_some());
        prop_assert_eq!(offered.is_some(), any_offerable);

        if let Some(activation) = offered {
            // Some instance carrying that name is offerable.
            prop_assert!(
                workflow
                    .instances
                    .iter()
                    .filter(|node| node.name == activation.instance())
                    .any(|node| activation_for(&workflow, &arguments, &passes_of(&workflow, &produced), node).is_some())
            );
        }
    }
}

#[cfg(test)]
#[test]
fn no_part_offered_past_the_most() {
    // `work` takes two parts of a list of three: asked alone, the scheduler offers a and b and
    // then nothing, the list due for gathering as two taken of three.
    let mut source = IdSource::new();
    let work = instance("work", "Work", &[("item", "split")]).at_most("item", 2);
    let workflow = definition(
        vec![
            node_type("Src", &[], "item"),
            node_type("Work", &[("item", "item")], "done"),
        ],
        vec![instance("split", "Src", &[]), work],
        &["work"],
    );
    let arguments = Arguments::new();
    let mut passes = Passes::new(&workflow, HashMap::new());
    let items = ["a", "b", "c"]
        .map(|item| Context::text(&mut source, context_type("item"), item).expect("issues"));
    let list = Context::compose(&mut source, context_type("item"), &items, " ").expect("issues");
    passes.walked("split", &list);
    for item in ["a", "b"] {
        assert!(next_gathering(&workflow, &arguments, &passes).is_none());
        let offered = next_activation(&workflow, &arguments, &passes).expect("a part to work");
        assert_eq!(offered.inputs()[0].1.render(), item);
        passes.produced(&offered, &ctx(&mut source, "done"));
    }
    assert!(next_activation(&workflow, &arguments, &passes).is_none());
    let due = next_gathering(&workflow, &arguments, &passes).expect("both have their outputs");
    assert_eq!((due.parts.len(), due.short), (2, Some((2, 3))));
}
