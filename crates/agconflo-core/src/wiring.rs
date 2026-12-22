//! The wiring validator: one workflow definition compared against the node
//! types it names, and everything wrong with it reported at once.

use std::collections::{HashMap, HashSet, VecDeque};

use crate::ContextType;
use crate::clock::Clocks;
use crate::defect::{
    BranchEndingFault, GoesOnFault, InputFault, PassFailureFault, SupplierFault, WiringDefect,
};
use crate::workflow::{
    Binding, EndingBranch, GlobalSource, NodeInstance, NodeType, Parameter, WorkflowDefinition,
};

/// Every wiring defect `definition` carries, and nothing at all for one that
/// carries none, in the definition's own order: each instance in turn, then the
/// signature. A definition carrying none of those is asked next for every cycle
/// nothing starts, and one carrying none of those either for every instance
/// whose inputs share no pass.
///
/// Nothing in the first round returns early, and the signature is checked with
/// everything else. An instance whose name another carries too, and the wires
/// of a parameter bound more than once, are reported and not looked behind.
// @Every instance walked and everything collected,IMPL_WIRING_WALK,impl,[CREQ_VALIDATOR_EVERY_DEFECT, CREQ_VALIDATOR_ACCEPTS_WELL_FORMED]
pub fn validate_wiring(definition: &WorkflowDefinition) -> Vec<WiringDefect> {
    let mut defects = Vec::new();
    let declarations = by_name(&definition.node_types, |declared| &declared.name);
    let instances = by_name(&definition.instances, |instance| &instance.name);
    let shared = repeated(
        definition
            .instances
            .iter()
            .map(|instance| instance.name.as_str()),
    );

    let mut reported = HashSet::new();
    for instance in &definition.instances {
        if shared.contains(instance.name.as_str()) {
            report_shared_name(instance, &mut reported, &mut defects);
            continue;
        }
        check_instance(instance, &declarations, &instances, &shared, &mut defects);
        check_orders(instance, &instances, &mut defects);
        check_calls(instance, &declarations, &mut defects);
        check_uses(instance, &declarations, &mut defects);
        check_branches(instance, definition, &declarations, &mut defects);
        check_each(instance, &declarations, &mut defects);
        check_goes_on(instance, &declarations, &mut defects);
        check_failed(instance, &declarations, &instances, &mut defects);
        check_pass_failure(instance, definition, &declarations, &mut defects);
    }
    check_signature(definition, &mut defects);
    check_output_resolves(definition, &instances, &mut defects);
    check_output_not_a_router(definition, &instances, &declarations, &mut defects);
    check_endings(definition, &instances, &declarations, &mut defects);
    check_node_endings(definition, &instances, &declarations, &mut defects);
    check_inputs_named_once(definition, &mut defects);
    check_globals(definition, &instances, &declarations, &shared, &mut defects);

    // Passes are worked out from bindings that resolve, so they are asked of
    // a definition whose wiring is otherwise sound, and pairing of one whose
    // every cycle starts.
    if defects.is_empty() {
        check_cycles_started(definition, &mut defects);
    }
    if defects.is_empty() {
        check_pairing(definition, &mut defects);
    }

    defects
}

/// A lookup from a name to the first thing carrying it.
fn by_name<'a, T>(items: &'a [T], name: impl Fn(&'a T) -> &'a str) -> HashMap<&'a str, &'a T> {
    let mut by_name = HashMap::new();
    for item in items {
        by_name.entry(name(item)).or_insert(item);
    }
    by_name
}

/// The names that occur more than once among `names`.
fn repeated<'a>(names: impl IntoIterator<Item = &'a str>) -> HashSet<&'a str> {
    let mut seen = HashSet::new();
    names
        .into_iter()
        .filter(|&name| !seen.insert(name))
        .collect()
}

/// An instance whose name another instance carries too: the name is reported
/// the first time it is met, once however many instances carry it, and the
/// instance is not looked at further.
// @A shared name reported once and nothing behind it checked,IMPL_WIRING_INSTANCE_NAMED_ONCE,impl,[CREQ_VALIDATOR_INSTANCE_NAMED_ONCE]
fn report_shared_name<'a>(
    instance: &'a NodeInstance,
    reported: &mut HashSet<&'a str>,
    defects: &mut Vec<WiringDefect>,
) {
    if reported.insert(instance.name.as_str()) {
        defects.push(WiringDefect::RepeatedInstance {
            instance: instance.name.clone(),
        });
    }
}

/// One instance against the declaration it names. An instance without one is
/// reported and left, and the rest of the definition is still walked.
// @An instance checked against the type it names,IMPL_WIRING_INSTANCE_TYPE,impl,[CREQ_VALIDATOR_BINDING_RESOLVES]
fn check_instance(
    instance: &NodeInstance,
    declarations: &HashMap<&str, &NodeType>,
    instances: &HashMap<&str, &NodeInstance>,
    shared: &HashSet<&str>,
    defects: &mut Vec<WiringDefect>,
) {
    let Some(declaration) = declarations.get(instance.node_type.as_str()) else {
        defects.push(WiringDefect::UnresolvedNodeType {
            instance: instance.name.clone(),
            unresolved: instance.node_type.clone(),
        });
        return;
    };

    check_bindings(
        instance,
        declaration,
        declarations,
        instances,
        shared,
        defects,
    );
}

/// Every binding fills a parameter its instance's type declares, and each source it names is an
/// instance the definition carries: a defect for each, both ends looked at whatever the other is,
/// a parameter at its first binding only, and a source several instances share never compared.
// @Every binding's source resolved,IMPL_WIRING_BINDING_SOURCE,impl,[CREQ_VALIDATOR_BINDING_RESOLVES]
fn check_bindings(
    instance: &NodeInstance,
    declaration: &NodeType,
    declarations: &HashMap<&str, &NodeType>,
    instances: &HashMap<&str, &NodeInstance>,
    shared: &HashSet<&str>,
    defects: &mut Vec<WiringDefect>,
) {
    let bound_twice = repeated(
        instance
            .bindings
            .iter()
            .map(|binding| binding.parameter.as_str()),
    );
    let mut looked_at = HashSet::new();

    for binding in &instance.bindings {
        if !looked_at.insert(binding.parameter.as_str()) {
            continue;
        }
        let parameter = declared_parameter(instance, declaration, binding, defects);
        if bound_more_than_once(instance, binding, &bound_twice, defects) {
            continue;
        }
        for (named, input, failure, _) in binding.sources() {
            let Some(source) = instances.get(named) else {
                defects.push(WiringDefect::UnresolvedInstance {
                    instance: instance.name.clone(),
                    parameter: binding.parameter.clone(),
                    unresolved: named.to_owned(),
                });
                continue;
            };
            if shared.contains(named) {
                continue;
            }
            let Some(parameter) = parameter else {
                continue;
            };
            match input {
                None if failure => {
                    check_failure_taken(instance, parameter, binding, source, defects);
                }
                None => {
                    check_binding_type(instance, parameter, binding, source, declarations, defects);
                }
                Some(input) => {
                    check_input_taken(
                        instance,
                        parameter,
                        binding,
                        input,
                        source,
                        declarations,
                        defects,
                    );
                }
            }
        }
    }
}

/// The instances `instance` comes after: each one the definition carries, other than itself,
/// and named once - a defect for each that is not, a name named more than once reported once.
// @Every order resolved and named once and none after itself,IMPL_WIRING_ORDERS,impl,[CREQ_VALIDATOR_ORDER_RESOLVES, CREQ_VALIDATOR_ORDER_ONCE, CREQ_VALIDATOR_ORDER_CYCLE_STARTED],[DEC_ORDER_WAITS_AS_A_BINDING, DEC_ORDER_WRITTEN_AS_AFTER]
fn check_orders(
    instance: &NodeInstance,
    instances: &HashMap<&str, &NodeInstance>,
    defects: &mut Vec<WiringDefect>,
) {
    let twice = repeated(instance.after.iter().map(|after| after.instance.as_str()));
    let mut looked_at = HashSet::new();
    for after in &instance.after {
        let named = after.instance.as_str();
        if !looked_at.insert(named) {
            continue;
        }
        if twice.contains(named) {
            defects.push(WiringDefect::RepeatedOrder {
                instance: instance.name.clone(),
                repeated: named.to_owned(),
            });
        }
        if named == instance.name {
            defects.push(WiringDefect::OrderedAfterItself {
                instance: instance.name.clone(),
            });
        } else if !instances.contains_key(named) {
            defects.push(WiringDefect::UnresolvedOrder {
                instance: instance.name.clone(),
                unresolved: named.to_owned(),
            });
        }
    }
}

/// Whether the parameter `binding` fills is bound more than once on its
/// instance - and if it is, a defect saying so. Its caller then checks none of
/// that parameter's bindings for a source or a type.
// @A parameter bound twice reported once and none of its wires checked,IMPL_WIRING_PARAMETER_BOUND_ONCE,impl,[CREQ_VALIDATOR_PARAMETER_BOUND_ONCE]
fn bound_more_than_once(
    instance: &NodeInstance,
    binding: &Binding,
    bound_twice: &HashSet<&str>,
    defects: &mut Vec<WiringDefect>,
) -> bool {
    let twice = bound_twice.contains(binding.parameter.as_str());
    if twice {
        defects.push(WiringDefect::RepeatedBinding {
            instance: instance.name.clone(),
            parameter: binding.parameter.clone(),
        });
    }
    twice
}

/// The parameter `binding` fills, as its instance's type declares it in either
/// list - or nothing, and a defect saying so. A requested global is not a
/// parameter. Only an instance whose declaration resolved gets here.
// @Every bound parameter declared by its instance's type,IMPL_WIRING_PARAMETER_DECLARED,impl,[CREQ_VALIDATOR_PARAMETER_DECLARED],[DEC_EVERY_INPUT_REQUIRED]
fn declared_parameter<'d>(
    instance: &NodeInstance,
    declaration: &'d NodeType,
    binding: &Binding,
    defects: &mut Vec<WiringDefect>,
) -> Option<&'d Parameter> {
    let declared = declaration
        .required
        .iter()
        .find(|parameter| parameter.name == binding.parameter);
    if declared.is_none() {
        defects.push(WiringDefect::UndeclaredParameter {
            instance: instance.name.clone(),
            parameter: binding.parameter.clone(),
        });
    }
    declared
}

/// The type declared for a parameter and the type declared for the output wired
/// to it are the same name, exactly. Reached for every binding whose wire can be
/// compared; a parameter the type does not declare, and a producer of a node
/// type the definition does not carry, are never compared.
// @Both ends of a wire declare one context type,IMPL_WIRING_TYPES_AGREE,impl,[CREQ_VALIDATOR_TYPES_AGREE]
fn check_binding_type(
    instance: &NodeInstance,
    parameter: &Parameter,
    binding: &Binding,
    source: &NodeInstance,
    declarations: &HashMap<&str, &NodeType>,
    defects: &mut Vec<WiringDefect>,
) {
    let Some(producer) = declarations.get(source.node_type.as_str()) else {
        return;
    };
    // A router declares no output.
    let Some(output) = producer.output() else {
        push_router_output_taken(instance, binding, source, defects);
        return;
    };

    if *output != parameter.context_type {
        defects.push(WiringDefect::ContextTypeDisagreement {
            instance: instance.name.clone(),
            parameter: binding.parameter.clone(),
            expected: parameter.context_type.clone(),
            produced: output.clone(),
        });
    }
}

/// The failure of `source` that `binding` takes is one `source` declares, and where the binding
/// names no other kind of source, of the type of the parameter it fills - or the defect saying not.
// @A failure taken of the type its instance declares,IMPL_WIRING_FAILURE_TAKEN,impl,[CREQ_VALIDATOR_PASS_FAILURE_TAKEN],[DEC_PASS_FAILURE_DECLARED_ON_THE_INSTANCE, DEC_FAILURE_TOLD_APART_BY_TYPE]
fn check_failure_taken(
    instance: &NodeInstance,
    parameter: &Parameter,
    binding: &Binding,
    source: &NodeInstance,
    defects: &mut Vec<WiringDefect>,
) {
    let Some(failed) = &source.failed else {
        defects.push(WiringDefect::FailureUndeclared {
            instance: instance.name.clone(),
            parameter: binding.parameter.clone(),
            source: source.name.clone(),
        });
        return;
    };
    // Beside an output, a failure comes as its own type, which tells it apart.
    let beside_output = binding.sources().iter().any(|&(_, _, failure, _)| !failure);
    if !beside_output && *failed != parameter.context_type {
        defects.push(WiringDefect::ContextTypeDisagreement {
            instance: instance.name.clone(),
            parameter: binding.parameter.clone(),
            expected: parameter.context_type.clone(),
            produced: failed.clone(),
        });
    }
}

/// The defect of `binding` taking the output of `router`, which makes none.
// @A binding of a router's output a defect,IMPL_WIRING_ROUTER_OUTPUT_TAKEN,impl,[CREQ_VALIDATOR_ROUTER_GIVES_ONLY_INPUTS],[DEC_ROUTER_PASSES_ON_ITS_INPUTS]
fn push_router_output_taken(
    instance: &NodeInstance,
    binding: &Binding,
    router: &NodeInstance,
    defects: &mut Vec<WiringDefect>,
) {
    defects.push(WiringDefect::RouterOutputTaken {
        instance: instance.name.clone(),
        parameter: binding.parameter.clone(),
        router: router.name.clone(),
    });
}

/// The one output a definition designates is not a router's, which makes
/// none; checked only when it resolves to an instance of a type the definition
/// carries.
// @A router designated as the output a defect,IMPL_WIRING_ROUTER_DESIGNATED,impl,[CREQ_VALIDATOR_ROUTER_GIVES_ONLY_INPUTS],[DEC_ROUTER_PASSES_ON_ITS_INPUTS]
fn check_output_not_a_router(
    definition: &WorkflowDefinition,
    instances: &HashMap<&str, &NodeInstance>,
    declarations: &HashMap<&str, &NodeType>,
    defects: &mut Vec<WiringDefect>,
) {
    let [output] = definition.designated_outputs.as_slice() else {
        return;
    };
    let routes = instances
        .get(output.as_str())
        .and_then(|instance| declarations.get(instance.node_type.as_str()))
        .is_some_and(|declared| declared.routes());
    if routes {
        defects.push(WiringDefect::RouterDesignated {
            definition: definition.name.clone(),
            router: output.clone(),
        });
    }
}

/// The type of the input `input` of `source`, an instance of the node type `declared`, as whatever
/// takes it is given it, or why it could not be: its node type declares none, or it is a list taken
/// in rounds.
// @An input held to its node type and off a list taken in rounds,IMPL_WIRING_INPUT_FITS,impl,[CREQ_VALIDATOR_ROUTED_INPUT, CREQ_VALIDATOR_INPUT_NOT_IN_ROUNDS],[DEC_INPUT_OF_ANY_STEP, DEC_INPUT_TAKEN_BY_PARTS_IS_ITS_LIST]
fn input_type<'d>(
    source: &NodeInstance,
    declared: &'d NodeType,
    input: &str,
) -> Result<&'d ContextType, InputFault> {
    let mut parameters = declared.required.iter();
    let Some(parameter) = parameters.find(|parameter| parameter.name == input) else {
        return Err(InputFault::NotDeclared);
    };
    let in_rounds = |own: &Binding| own.parameter == input && own.each && own.rounds.is_some();
    if source.bindings.iter().any(in_rounds) {
        return Err(InputFault::InRounds);
    }
    Ok(&parameter.context_type)
}

/// A binding taking `input` of `source` takes one that can be handed on, and the
/// parameter it fills is declared for that input's type. A source of a node
/// type the definition does not carry is never compared.
// @An input taken of an instance declaring it,IMPL_WIRING_ROUTED_INPUT,impl,[CREQ_VALIDATOR_ROUTED_INPUT, CREQ_VALIDATOR_TYPES_AGREE],[DEC_ROUTER_PASSES_ON_ITS_INPUTS, DEC_INPUT_OF_ANY_STEP]
fn check_input_taken(
    instance: &NodeInstance,
    parameter: &Parameter,
    binding: &Binding,
    input: &str,
    source: &NodeInstance,
    declarations: &HashMap<&str, &NodeType>,
    defects: &mut Vec<WiringDefect>,
) {
    let Some(declared) = declarations.get(source.node_type.as_str()) else {
        return;
    };
    match input_type(source, declared, input) {
        Err(fault) => defects.push(WiringDefect::InputUnfit {
            instance: instance.name.clone(),
            parameter: binding.parameter.clone(),
            source: source.name.clone(),
            input: input.to_owned(),
            fault,
        }),
        Ok(given) if *given != parameter.context_type => {
            defects.push(WiringDefect::ContextTypeDisagreement {
                instance: instance.name.clone(),
                parameter: binding.parameter.clone(),
                expected: parameter.context_type.clone(),
                produced: given.clone(),
            });
        }
        Ok(_) => {}
    }
}

/// Every node type an instance declares a call to is one the definition
/// carries, and has a name matching `^[a-zA-Z0-9_-]{1,64}$`, whole and counted
/// in characters. Checked whatever the instance's own node type turned out to
/// be, the name whether or not it resolves; a name listed twice is looked at
/// once.
// @Every call resolved and its name one every provider accepts,IMPL_WIRING_CALLS,impl,[CREQ_VALIDATOR_CALL_RESOLVES, CREQ_VALIDATOR_CALL_NAME],[DEC_TOOL_NAMES_PORTABLE]
fn check_calls(
    instance: &NodeInstance,
    declarations: &HashMap<&str, &NodeType>,
    defects: &mut Vec<WiringDefect>,
) {
    let mut looked_at = HashSet::new();
    for call in &instance.calls {
        if !looked_at.insert(call.as_str()) {
            continue;
        }
        match declarations.get(call.as_str()) {
            None => defects.push(WiringDefect::UnresolvedCall {
                instance: instance.name.clone(),
                unresolved: call.clone(),
            }),
            // @A call to a router a defect,IMPL_WIRING_ROUTER_CALLED,impl,[CREQ_VALIDATOR_ROUTER_GIVES_ONLY_INPUTS],[DEC_ROUTER_PASSES_ON_ITS_INPUTS]
            Some(declared) if declared.routes() => defects.push(WiringDefect::RouterCalled {
                instance: instance.name.clone(),
                router: call.clone(),
            }),
            Some(_) => {}
        }
        if !portable(call) {
            defects.push(WiringDefect::UnportableCallName {
                instance: instance.name.clone(),
                name: call.clone(),
            });
        }
    }
}

/// Every node type an instance's script may call is one the definition carries, and no router's,
/// which gives nothing back; a name listed twice is looked at once.
// @What a script calls resolved to a type that gives something back,IMPL_WIRING_USES,impl,[CREQ_VALIDATOR_USE_RESOLVES],[DEC_USES_APART_FROM_CALLS]
fn check_uses(
    instance: &NodeInstance,
    declarations: &HashMap<&str, &NodeType>,
    defects: &mut Vec<WiringDefect>,
) {
    let mut looked_at = HashSet::new();
    for used in &instance.uses {
        if !looked_at.insert(used.as_str()) {
            continue;
        }
        match declarations.get(used.as_str()) {
            None => defects.push(WiringDefect::UnresolvedUse {
                instance: instance.name.clone(),
                unresolved: used.clone(),
            }),
            Some(declared) if declared.routes() => defects.push(WiringDefect::RouterUsed {
                instance: instance.name.clone(),
                router: used.clone(),
            }),
            Some(_) => {}
        }
    }
}

/// The branches an instance declares against the edges out of it: none where its node type does
/// not route, and on a router every instance entered in a branch and none not entered, no two
/// branches naming the same instances but one the workflow ends on.
// @A router's branches checked against the edges out of it,IMPL_WIRING_BRANCHES,impl,[CREQ_VALIDATOR_BRANCHES],[DEC_ROUTER_BRANCHES_DECLARED]
fn check_branches(
    instance: &NodeInstance,
    definition: &WorkflowDefinition,
    declarations: &HashMap<&str, &NodeType>,
    defects: &mut Vec<WiringDefect>,
) {
    let Some(declaration) = declarations.get(instance.node_type.as_str()) else {
        return;
    };
    if !declaration.routes() {
        if !instance.branches.is_empty() {
            defects.push(WiringDefect::BranchesNotRouted {
                instance: instance.name.clone(),
            });
        }
        return;
    }

    let mut entered: Vec<&str> = Vec::new();
    for consumer in &definition.instances {
        if consumer.reads_from(&instance.name) && !entered.contains(&consumer.name.as_str()) {
            entered.push(&consumer.name);
        }
    }
    for &consumer in &entered {
        if !instance
            .branches
            .iter()
            .any(|branch| branch.instances.iter().any(|named| named == consumer))
        {
            defects.push(WiringDefect::InstanceInNoBranch {
                instance: instance.name.clone(),
                entered: consumer.to_owned(),
            });
        }
    }

    let mut sets: Vec<(&str, HashSet<&str>)> = Vec::new();
    for branch in &instance.branches {
        let mut looked_at = HashSet::new();
        for named in &branch.instances {
            if looked_at.insert(named.as_str()) && !entered.contains(&named.as_str()) {
                defects.push(WiringDefect::BranchNamesUnentered {
                    instance: instance.name.clone(),
                    branch: branch.name.clone(),
                    named: named.clone(),
                });
            }
        }
        // @A branch the workflow ends on told from others by its name,IMPL_WIRING_ENDING_BRANCH_APART,impl,[CREQ_VALIDATOR_BRANCHES, CREQ_VALIDATOR_BRANCH_NAMES_APART],[DEC_BRANCH_TAKEN_BY_ITS_NAME]
        if ends_on(definition, &instance.name, &branch.name) {
            continue;
        }
        match sets.iter().find(|(_, set)| *set == looked_at) {
            Some((first, _)) => defects.push(WiringDefect::RepeatedBranch {
                instance: instance.name.clone(),
                first: (*first).to_owned(),
                repeated: branch.name.clone(),
            }),
            None => sets.push((&branch.name, looked_at)),
        }
    }

    let ended = |name: &str| ends_on(definition, &instance.name, name);
    if !instance.branches.iter().any(|branch| ended(&branch.name)) {
        return;
    }
    for branch in &instance.branches {
        let named = |other: &crate::workflow::Branch| other.instances.contains(&branch.name);
        if branch.instances.is_empty() && instance.branches.iter().any(named) {
            defects.push(WiringDefect::BranchCalledAsAnInstance {
                instance: instance.name.clone(),
                branch: branch.name.clone(),
            });
        }
    }
}

/// Whether one of `definition`'s endings is on the branch `branch` of `router`.
fn ends_on(definition: &WorkflowDefinition, router: &str, branch: &str) -> bool {
    definition.endings.iter().any(|ending| {
        ending.instance == router && ending.branch.as_ref().is_some_and(|on| on.branch == branch)
    })
}

/// Why no run could end on `on`, a branch of `router`, `declared` its node type: it is no router,
/// declares no such branch or input, or the branch names instances; `None` where one could.
// @A branch a workflow ends on held to what its router declares,IMPL_WIRING_ENDING_BRANCH,impl,[CREQ_VALIDATOR_ENDING_BRANCH_FITS],[DEC_WORKFLOW_ENDS_ON_A_BRANCH, DEC_ENDING_BRANCH_NAMES_NO_INSTANCE]
fn branch_ending_fault(
    router: &NodeInstance,
    declared: &NodeType,
    on: &EndingBranch,
) -> Option<BranchEndingFault> {
    let branch = on.branch.clone();
    if !declared.routes() {
        return Some(BranchEndingFault::NotARouter { branch });
    }
    let Some(found) = router.branches.iter().find(|own| own.name == branch) else {
        return Some(BranchEndingFault::NoSuchBranch { branch });
    };
    if !found.instances.is_empty() {
        return Some(BranchEndingFault::NamesInstances {
            branch,
            instances: found.instances.clone(),
        });
    }
    if !declared.required.iter().any(|own| own.name == on.input) {
        return Some(BranchEndingFault::NoSuchInput {
            input: on.input.clone(),
        });
    }
    None
}

/// The bindings `instance` takes part by part: each beside an input, a first context or
/// alternatives, or on a router's instance, a defect, and more than one a defect naming them all.
/// A node type that does not resolve is not asked whether it routes.
// @Bindings taken part by part checked where they stand,IMPL_WIRING_EACH,impl,[CREQ_VALIDATOR_EACH_ONCE, CREQ_VALIDATOR_EACH_OF_AN_OUTPUT, CREQ_VALIDATOR_EACH_NOT_OF_ALTERNATIVES],[DEC_EACH_OF_AN_OUTPUT_OR_AN_ARGUMENT]
fn check_each(
    instance: &NodeInstance,
    declarations: &HashMap<&str, &NodeType>,
    defects: &mut Vec<WiringDefect>,
) {
    let routes = declarations
        .get(instance.node_type.as_str())
        .is_some_and(|declared| declared.routes());
    let each: Vec<&Binding> = instance.bindings.iter().filter(|b| b.each).collect();
    for binding in &each {
        if routes
            || binding.input.is_some()
            || binding.first.is_some()
            || !binding.alternatives.is_empty()
        {
            defects.push(WiringDefect::EachUnfit {
                instance: instance.name.clone(),
                parameter: binding.parameter.clone(),
            });
        }
    }
    if each.len() > 1 {
        defects.push(WiringDefect::EachTwice {
            instance: instance.name.clone(),
            parameters: each.iter().map(|b| b.parameter.clone()).collect(),
        });
    }
}

/// The endings each binding of `instance` names its list to go on at: a defect for each where the
/// binding takes no list, and for one its node type declares first or not at all. A node type
/// that does not resolve is asked for none.
// @The endings a list goes on at held to its node type's,IMPL_WIRING_GOES_ON,impl,[CREQ_VALIDATOR_GOES_ON_FITS],[DEC_LIST_GOES_ON_AT_NAMED_ENDINGS]
fn check_goes_on(
    instance: &NodeInstance,
    declarations: &HashMap<&str, &NodeType>,
    defects: &mut Vec<WiringDefect>,
) {
    let Some(declared) = declarations.get(instance.node_type.as_str()) else {
        return;
    };
    for binding in &instance.bindings {
        for ending in &binding.goes_on {
            let fault = match declared.endings.iter().position(|own| own == ending) {
                _ if !binding.each => GoesOnFault::WithoutEach,
                None => GoesOnFault::NotDeclared,
                Some(0) => GoesOnFault::First,
                Some(_) => continue,
            };
            defects.push(WiringDefect::GoesOnUnfit {
                instance: instance.name.clone(),
                parameter: binding.parameter.clone(),
                ending: ending.clone(),
                fault,
            });
        }
    }
}

/// The bindings of `instance` saying what a failed part is: one taking nothing part by part, or
/// naming the type its node type gives back, a defect; and one taking part by part the list of an
/// instance whose binding takes failed parts, a defect. A source that does not resolve is left.
// @Failed parts declared only where they can be told apart,IMPL_WIRING_FAILED,impl,[CREQ_VALIDATOR_FAILED_TOLD_APART, CREQ_VALIDATOR_EACH_NOT_OF_FAILED],[DEC_FAILED_ITEM_A_PART_OF_ITS_TYPE]
fn check_failed(
    instance: &NodeInstance,
    declarations: &HashMap<&str, &NodeType>,
    instances: &HashMap<&str, &NodeInstance>,
    defects: &mut Vec<WiringDefect>,
) {
    let output = declarations
        .get(instance.node_type.as_str())
        .and_then(|declared| declared.output());
    for binding in &instance.bindings {
        if let Some(failed) = &binding.failed
            && (!binding.each || output == Some(failed))
        {
            defects.push(WiringDefect::FailedUnfit {
                instance: instance.name.clone(),
                parameter: binding.parameter.clone(),
            });
        }
        let takes_failures = |source: &NodeInstance| {
            source
                .bindings
                .iter()
                .any(|own| own.each && own.failed.is_some())
        };
        if binding.each
            && let Some((source, _, _, _)) = binding.sources().first()
            && let Some(source) = instances.get(source)
            && takes_failures(source)
        {
            defects.push(WiringDefect::EachOfFailed {
                instance: instance.name.clone(),
                parameter: binding.parameter.clone(),
                source: binding.source.clone(),
            });
        }
    }
}

/// An instance whose failure is its pass's result declares it where a failure can be told apart
/// and taken, and some binding takes it - or the defect saying which is not so.
// @An instance's failure declared where it can be its pass's result and taken,IMPL_WIRING_PASS_FAILURE,impl,[CREQ_VALIDATOR_PASS_FAILURE_FITS, CREQ_VALIDATOR_PASS_FAILURE_TAKEN],[DEC_PASS_FAILURE_DECLARED_ON_THE_INSTANCE]
fn check_pass_failure(
    instance: &NodeInstance,
    definition: &WorkflowDefinition,
    declarations: &HashMap<&str, &NodeType>,
    defects: &mut Vec<WiringDefect>,
) {
    let Some(failed) = &instance.failed else {
        return;
    };
    let declared = declarations.get(instance.node_type.as_str());
    let fault = if declared.is_some_and(|declared| declared.routes()) {
        Some(PassFailureFault::Router)
    } else if declared.is_some_and(|declared| !declared.endings.is_empty()) {
        Some(PassFailureFault::Endings)
    } else if declared.and_then(|declared| declared.output()) == Some(failed) {
        Some(PassFailureFault::LikeItsOutput)
    } else if instance.bindings.iter().any(|binding| binding.each) {
        Some(PassFailureFault::PartByPart)
    } else if definition.designated_outputs.contains(&instance.name)
        || definition
            .endings
            .iter()
            .any(|ending| ending.instance == instance.name)
    {
        Some(PassFailureFault::Output)
    } else {
        None
    };
    if let Some(fault) = fault {
        defects.push(WiringDefect::PassFailureUnfit {
            instance: instance.name.clone(),
            fault,
        });
        return;
    }
    let taken = definition.instances.iter().any(|reader| {
        reader.bindings.iter().any(|binding| {
            binding
                .sources()
                .iter()
                .any(|&(source, _, failure, _)| failure && source == instance.name)
        })
    });
    if !taken {
        defects.push(WiringDefect::PassFailureUntaken {
            instance: instance.name.clone(),
        });
    }
}

/// Whether `name` matches `^[a-zA-Z0-9_-]{1,64}$`.
pub(crate) fn portable(name: &str) -> bool {
    (1..=64).contains(&name.len())
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// The definition designates exactly one output, or none beside the endings it names in its
/// place: counted rather than tested for absence, and checked in the walk with everything else.
// @Exactly one designated output or endings in its place,IMPL_WIRING_SIGNATURE,impl,[CREQ_VALIDATOR_ONE_OUTPUT],[DEC_SIGNATURE_WITH_ENDINGS, DEC_ENDINGS_DECLARED_BY_THE_WORKFLOW]
fn check_signature(definition: &WorkflowDefinition, defects: &mut Vec<WiringDefect>) {
    let designated = definition.designated_outputs.len();
    if !definition.endings.is_empty() {
        if designated > 0 {
            defects.push(WiringDefect::EndingsBesideOutput {
                definition: definition.name.clone(),
            });
        }
        return;
    }
    if designated != 1 {
        defects.push(WiringDefect::SignatureOutputs {
            definition: definition.name.clone(),
            designated,
        });
    }
}

/// Each ending of `definition` names one of its instances, a router only with a branch it can end
/// on, and no instance and ending or branch of it another names, each fault reported as written,
/// in the order the definition names them.
// @Each ending resolved to what it alone names,IMPL_WIRING_ENDINGS,impl,[CREQ_VALIDATOR_ENDINGS_RESOLVE],[DEC_ENDINGS_DECLARED_BY_THE_WORKFLOW, DEC_WORKFLOW_ENDS_ON_A_BRANCH]
fn check_endings(
    definition: &WorkflowDefinition,
    instances: &HashMap<&str, &NodeInstance>,
    declarations: &HashMap<&str, &NodeType>,
    defects: &mut Vec<WiringDefect>,
) {
    let mut on: Vec<(&str, Option<&str>, Vec<String>)> = Vec::new();
    let mut branches: Vec<(&str, &str, Vec<String>)> = Vec::new();
    for ending in &definition.endings {
        let Some(instance) = instances.get(ending.instance.as_str()) else {
            defects.push(WiringDefect::UnresolvedEnding {
                definition: definition.name.clone(),
                ending: ending.name.clone(),
                unresolved: ending.instance.clone(),
            });
            continue;
        };
        let declared = declarations.get(instance.node_type.as_str());
        if let Some(branch) = &ending.branch {
            let fault = declared.and_then(|own| branch_ending_fault(instance, own, branch));
            if let Some(fault) = fault {
                defects.push(WiringDefect::BranchEndingUnfit {
                    definition: definition.name.clone(),
                    ending: ending.name.clone(),
                    router: ending.instance.clone(),
                    fault,
                });
            }
            let same = |(router, named, _): &&mut (&str, &str, Vec<String>)| {
                *router == ending.instance && *named == branch.branch
            };
            match branches.iter_mut().find(same) {
                Some((_, _, endings)) => endings.push(ending.name.clone()),
                None => branches.push((
                    ending.instance.as_str(),
                    branch.branch.as_str(),
                    vec![ending.name.clone()],
                )),
            }
            continue;
        }
        if declared.is_some_and(|declared| declared.routes()) {
            defects.push(WiringDefect::RouterEnding {
                definition: definition.name.clone(),
                ending: ending.name.clone(),
                router: ending.instance.clone(),
            });
        }
        // @The input a workflow ends with one its instance could hand on,IMPL_WIRING_ENDING_INPUT,impl,[CREQ_VALIDATOR_ENDING_INPUT_FITS],[DEC_ENDING_GIVES_AN_INPUT]
        if let (Some(declared), Some(input)) = (declared, &ending.input)
            && let Err(fault) = input_type(instance, declared, input)
        {
            defects.push(WiringDefect::EndingInputUnfit {
                definition: definition.name.clone(),
                ending: ending.name.clone(),
                instance: ending.instance.clone(),
                input: input.clone(),
                fault,
            });
        }
        let passed = ending.ending.as_deref();
        match on
            .iter_mut()
            .find(|(named, at, _)| *named == ending.instance && *at == passed)
        {
            Some((_, _, endings)) => endings.push(ending.name.clone()),
            None => on.push((ending.instance.as_str(), passed, vec![ending.name.clone()])),
        }
    }
    for (instance, _, endings) in on {
        if endings.len() > 1 {
            defects.push(WiringDefect::EndingsOnOneInstance {
                instance: instance.to_owned(),
                endings,
            });
        }
    }
    // @Endings passed on that one list makes together refused,IMPL_WIRING_ENDINGS_TOGETHER,impl,[CREQ_VALIDATOR_ENDINGS_TOLD_APART],[DEC_LIST_GONE_THROUGH_ENDS_TOGETHER]
    for instance in definition
        .instances
        .iter()
        .filter(|own| !own.goes_on().is_empty())
    {
        let first = declarations
            .get(instance.node_type.as_str())
            .and_then(|declared| declared.endings.first());
        let together: Vec<(&String, &String)> = definition
            .endings
            .iter()
            .filter(|ending| ending.instance == instance.name)
            .filter_map(|ending| Some((ending.ending.as_ref()?, &ending.name)))
            .filter(|(passed, _)| first == Some(*passed) || instance.goes_on().contains(passed))
            .collect();
        let passed: HashSet<&String> = together.iter().map(|(passed, _)| *passed).collect();
        if passed.len() > 1 {
            defects.push(WiringDefect::EndingsMadeTogether {
                instance: instance.name.clone(),
                endings: together.iter().map(|(_, name)| (*name).clone()).collect(),
            });
        }
    }
    for (router, branch, endings) in branches {
        if endings.len() > 1 {
            defects.push(WiringDefect::EndingsOnOneBranch {
                instance: router.to_owned(),
                branch: branch.to_owned(),
                endings,
            });
        }
    }
}

/// Each binding, alternative and workflow ending taking an instance with endings names one it
/// declares, none and no order names one elsewhere, and no such instance is the output; every
/// ending declared is taken, ordered after or passed on. Instances named nowhere are left.
// @A node type's endings each named where taken and taken somewhere,IMPL_WIRING_NODE_ENDINGS,impl,[CREQ_VALIDATOR_NODE_ENDINGS_TAKEN],[DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE, DEC_ENDINGS_DECLARED_BY_THE_WORKFLOW]
fn check_node_endings(
    definition: &WorkflowDefinition,
    instances: &HashMap<&str, &NodeInstance>,
    declarations: &HashMap<&str, &NodeType>,
    defects: &mut Vec<WiringDefect>,
) {
    let endings_of = |name: &str| -> &[String] {
        instances
            .get(name)
            .and_then(|instance| declarations.get(instance.node_type.as_str()))
            .map_or(&[], |declared| declared.endings.as_slice())
    };
    let fits = |source: &str, named: Option<&str>| {
        let declared = endings_of(source);
        match named {
            None => declared.is_empty(),
            Some(named) => declared.iter().any(|ending| ending == named),
        }
    };
    // Whether `name` is an instance whose node type does not route.
    let checked = |name: &str| {
        instances
            .get(name)
            .and_then(|instance| declarations.get(instance.node_type.as_str()))
            .is_some_and(|declared| !declared.routes())
    };
    let mut taken: HashSet<(String, String)> = HashSet::new();
    for instance in &definition.instances {
        for binding in &instance.bindings {
            for (source, input, failure, named) in binding.sources() {
                // @An input taken whichever ending was reached or on the passes of the one named,IMPL_WIRING_INPUT_ENDING,impl,[CREQ_VALIDATOR_NODE_ENDINGS_TAKEN],[DEC_INPUT_OF_ANY_STEP]
                let looked_at = match input {
                    Some(_) => named.is_some() && instances.contains_key(source),
                    None => !failure && checked(source),
                };
                if !looked_at {
                    continue;
                }
                if !fits(source, named) {
                    defects.push(WiringDefect::EndingUnfit {
                        instance: instance.name.clone(),
                        parameter: binding.parameter.clone(),
                        source: source.to_owned(),
                        named: named.map(str::to_owned),
                    });
                } else if let Some(named) = named {
                    taken.insert((source.to_owned(), named.to_owned()));
                }
            }
        }
        // @An order after an ending held to its instance's and taking it,IMPL_WIRING_ORDER_ENDING,impl,[CREQ_VALIDATOR_ORDER_ENDING_DECLARED, CREQ_VALIDATOR_NODE_ENDINGS_TAKEN],[DEC_ORDER_AFTER_AN_ENDING]
        for after in &instance.after {
            let Some(named) = &after.ending else {
                continue;
            };
            if !instances.contains_key(after.instance.as_str()) {
                continue;
            }
            if fits(&after.instance, Some(named)) {
                taken.insert((after.instance.clone(), named.clone()));
            } else {
                defects.push(WiringDefect::OrderEndingUnfit {
                    instance: instance.name.clone(),
                    after: after.instance.clone(),
                    named: named.clone(),
                });
            }
        }
    }
    for ending in &definition.endings {
        if ending.branch.is_some() || !checked(&ending.instance) {
            continue;
        }
        if !fits(&ending.instance, ending.ending.as_deref()) {
            defects.push(WiringDefect::PassedEndingUnfit {
                definition: definition.name.clone(),
                ending: ending.name.clone(),
                instance: ending.instance.clone(),
                named: ending.ending.clone(),
            });
        } else if let Some(named) = &ending.ending {
            taken.insert((ending.instance.clone(), named.clone()));
        }
    }
    // @The endings a list goes on at taken by its binding and the first with any of them,IMPL_WIRING_GONE_ON_TAKEN,impl,[CREQ_VALIDATOR_NODE_ENDINGS_TAKEN],[DEC_LIST_GONE_THROUGH_ENDS_TOGETHER]
    for instance in &definition.instances {
        let at = |ending: &String| (instance.name.clone(), ending.clone());
        let goes_on = instance.goes_on();
        if let Some(first) = endings_of(&instance.name).first() {
            if goes_on.iter().any(|ending| taken.contains(&at(ending))) {
                taken.insert(at(first));
            }
        }
        taken.extend(goes_on.iter().map(at));
    }
    // @An output ending in several ways refused,IMPL_WIRING_OUTPUT_WITH_ENDINGS,impl,[CREQ_VALIDATOR_NODE_ENDINGS_TAKEN],[DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE]
    for output in &definition.designated_outputs {
        let endings = endings_of(output);
        if !endings.is_empty() {
            defects.push(WiringDefect::OutputWithEndings {
                definition: definition.name.clone(),
                instance: output.clone(),
            });
            taken.extend(
                endings
                    .iter()
                    .map(|ending| (output.clone(), ending.clone())),
            );
        }
    }
    for instance in &definition.instances {
        for ending in endings_of(&instance.name) {
            if !taken.contains(&(instance.name.clone(), ending.clone())) {
                defects.push(WiringDefect::EndingUntaken {
                    instance: instance.name.clone(),
                    ending: ending.clone(),
                });
            }
        }
    }
}

/// Each global a node type reads is named as none of its parameters is and listed once: a defect
/// for each name that is not, reported once, whether or not an instance is of that type.
// @Every input of a node type named once,IMPL_WIRING_INPUTS_NAMED_ONCE,impl,[CREQ_VALIDATOR_INPUTS_NAMED_ONCE],[DEC_GLOBAL_GIVEN_AS_AN_INPUT]
fn check_inputs_named_once(definition: &WorkflowDefinition, defects: &mut Vec<WiringDefect>) {
    for declared in &definition.node_types {
        for (at, global) in declared.globals.iter().enumerate() {
            let same = |other: &&ContextType| *other == global;
            let earlier = declared.globals[..at].iter().any(|other| same(&other));
            let listed = declared.globals.iter().filter(same).count();
            let parameter = declared
                .required
                .iter()
                .any(|parameter| parameter.name == global.as_str());
            if !earlier && (listed > 1 || parameter) {
                defects.push(WiringDefect::InputNamedTwice {
                    node_type: declared.name.clone(),
                    global: global.clone(),
                });
            }
        }
    }
}

/// Each global `definition` supplies is supplied once, by an instance it carries whose one output
/// is of that type, and read by some instance: a defect for each that is not, in the order named.
/// A supplier sharing its name is not compared.
// @Every supplied global made by its instance and read,IMPL_WIRING_GLOBALS,impl,[CREQ_VALIDATOR_GLOBAL_SUPPLIED],[DEC_GLOBAL_FROM_AN_INSTANCE_OR_AN_ARGUMENT, DEC_GLOBAL_ONE_CONTEXT_A_RUN]
fn check_globals(
    definition: &WorkflowDefinition,
    instances: &HashMap<&str, &NodeInstance>,
    declarations: &HashMap<&str, &NodeType>,
    shared: &HashSet<&str>,
    defects: &mut Vec<WiringDefect>,
) {
    for (at, source) in definition.globals.iter().enumerate() {
        let global = &source.context_type;
        let earlier = definition.globals[..at]
            .iter()
            .filter(|earlier| earlier.context_type == *global)
            .count();
        if earlier == 1 {
            defects.push(WiringDefect::GlobalSuppliedTwice {
                definition: definition.name.clone(),
                global: global.clone(),
            });
        }
        match instances.get(source.instance.as_str()) {
            None => defects.push(WiringDefect::GlobalUnresolved {
                definition: definition.name.clone(),
                global: global.clone(),
                unresolved: source.instance.clone(),
            }),
            Some(_) if shared.contains(source.instance.as_str()) => {}
            Some(supplier) => {
                let declared = declarations.get(supplier.node_type.as_str());
                let fault =
                    declared.and_then(|declared| supplier_fault(supplier, declared, global));
                if let Some(fault) = fault {
                    defects.push(WiringDefect::SupplierUnfit {
                        instance: source.instance.clone(),
                        global: global.clone(),
                        fault,
                    });
                }
            }
        }
        let read = definition
            .instances
            .iter()
            .any(|instance| definition.globals_read_by(instance).contains(&global));
        if !read && earlier == 0 {
            defects.push(WiringDefect::GlobalUnread {
                definition: definition.name.clone(),
                global: global.clone(),
                instance: source.instance.clone(),
            });
        }
    }
}

/// Why `supplier`, of the type `declared`, cannot make the one context of `global` whatever
/// passes it runs on, or nothing.
fn supplier_fault(
    supplier: &NodeInstance,
    declared: &NodeType,
    global: &ContextType,
) -> Option<SupplierFault> {
    match declared.output() {
        None => Some(SupplierFault::Router),
        Some(output) if output != global => Some(SupplierFault::Produces(output.clone())),
        Some(_) if supplier.failed.is_some() => Some(SupplierFault::Failure),
        Some(_) if !declared.endings.is_empty() => Some(SupplierFault::Endings),
        Some(_) => None,
    }
}

/// Each instance supplying a global runs on the run's one pass and waits on no instance reading
/// that global: a defect for each that does not, in the order the globals are named. Asked of a
/// definition whose passes are sound.
// @Every supplier made once and before its readers,IMPL_WIRING_SUPPLIERS,impl,[CREQ_VALIDATOR_GLOBAL_MADE_ONCE, CREQ_VALIDATOR_SUPPLIER_WAITS_ON_NO_READER],[DEC_GLOBAL_ONE_CONTEXT_A_RUN, DEC_GLOBAL_WAITED_FOR]
fn check_suppliers(
    definition: &WorkflowDefinition,
    clocks: &Clocks,
    defects: &mut Vec<WiringDefect>,
) {
    for source in &definition.globals {
        if let Some(passes) = clocks.repeated(&source.instance) {
            defects.push(WiringDefect::SupplierUnfit {
                instance: source.instance.clone(),
                global: source.context_type.clone(),
                fault: SupplierFault::Passes(passes.to_owned()),
            });
        } else if let Some(reader) = reader_awaited(definition, source) {
            defects.push(WiringDefect::SupplierWaitsOnReader {
                instance: source.instance.clone(),
                global: source.context_type.clone(),
                reader: reader.to_owned(),
            });
        }
    }
}

/// The nearest instance reading the global of `source` among its supplier and every instance that
/// one waits on, through bindings, orders and the suppliers of the globals each reads, or nothing.
fn reader_awaited<'d>(
    definition: &'d WorkflowDefinition,
    source: &'d GlobalSource,
) -> Option<&'d str> {
    let instances = by_name(&definition.instances, |instance| &instance.name);
    let mut seen: HashSet<&str> = HashSet::from([source.instance.as_str()]);
    let mut pending: VecDeque<&str> = VecDeque::from([source.instance.as_str()]);
    while let Some(at) = pending.pop_front() {
        let Some(instance) = instances.get(at) else {
            continue;
        };
        let read = definition.globals_read_by(instance);
        if read.contains(&&source.context_type) {
            return Some(&instance.name);
        }
        let bound = instance.bindings.iter().flat_map(Binding::sources);
        let awaited = bound
            .map(|(named, _, _, _)| named)
            .chain(instance.after.iter().map(|after| after.instance.as_str()))
            .chain(
                read.iter()
                    .filter_map(|global| definition.supplier_of(global)),
            );
        for named in awaited {
            if seen.insert(named) {
                pending.push_back(named);
            }
        }
    }
    None
}

/// The one output a definition designates names one of its instances, checked
/// only when there is exactly one, and reported with the name as written.
// @The one designated output resolved,IMPL_WIRING_OUTPUT_RESOLVES,impl,[CREQ_VALIDATOR_OUTPUT_RESOLVES],[DEC_ONE_OUTPUT_KEY]
fn check_output_resolves(
    definition: &WorkflowDefinition,
    instances: &HashMap<&str, &NodeInstance>,
    defects: &mut Vec<WiringDefect>,
) {
    let [output] = definition.designated_outputs.as_slice() else {
        return;
    };
    if !instances.contains_key(output.as_str()) {
        defects.push(WiringDefect::UnresolvedOutput {
            definition: definition.name.clone(),
            unresolved: output.clone(),
        });
    }
}

/// Every cycle of `definition` no binding declaring its first context is on: each set of
/// instances reaching one another through orders and bindings declaring none, one instance
/// reading its own output among them, reported once with its instances in the definition's order.
// @A cycle nothing starts found,IMPL_WIRING_CYCLE_STARTED,impl,[CREQ_VALIDATOR_CYCLE_STARTED, CREQ_VALIDATOR_ORDER_CYCLE_STARTED],[DEC_CYCLE_STARTED_BY_A_FIRST, DEC_ORDER_WAITS_AS_A_BINDING]
fn check_cycles_started(definition: &WorkflowDefinition, defects: &mut Vec<WiringDefect>) {
    let reach = |from: &str| -> HashSet<&str> {
        let mut reached = HashSet::new();
        let mut pending = vec![from];
        while let Some(at) = pending.pop() {
            for consumer in &definition.instances {
                let ordered = consumer.after.iter().any(|after| after.instance == at);
                if (ordered
                    || consumer.bindings.iter().any(|binding| {
                        binding.first.is_none()
                            && binding.sources().iter().any(|(s, _, _, _)| *s == at)
                    }))
                    && reached.insert(consumer.name.as_str())
                {
                    pending.push(consumer.name.as_str());
                }
            }
        }
        reached
    };

    let mut placed: HashSet<&str> = HashSet::new();
    for first in &definition.instances {
        let first = first.name.as_str();
        if placed.contains(first) || !reach(first).contains(first) {
            continue;
        }
        let reached = reach(first);
        let members: Vec<&str> = definition
            .instances
            .iter()
            .map(|instance| instance.name.as_str())
            .filter(|&member| reached.contains(member) && reach(member).contains(first))
            .collect();
        placed.extend(&members);
        defects.push(WiringDefect::CycleUnstarted {
            instances: members.into_iter().map(str::to_owned).collect(),
        });
    }
}

/// Every instance of `definition` whose inputs share no pass, in the
/// definition's order, with the passes each of its inputs comes on; then every
/// binding whose sources are not alternatives; and with none of either, every supplier's defect.
// @Inputs sharing no pass found by the validator,IMPL_WIRING_PAIRED,impl,[CREQ_VALIDATOR_REPORTS_UNPAIRED, CREQ_VALIDATOR_REPORTS_SHARED_SOURCES],[DEC_UNPAIRED_IS_WIRING, DEC_ALTERNATIVES_IN_ONE_BINDING]
fn check_pairing(definition: &WorkflowDefinition, defects: &mut Vec<WiringDefect>) {
    let clocks = Clocks::new(definition);
    // @Rounds off a cycle found by the validator,IMPL_WIRING_ROUNDS_ON_A_CYCLE,impl,[CREQ_VALIDATOR_ROUNDS_ON_A_CYCLE],[DEC_ROUNDS_DECLARED_ON_THE_EACH_BINDING]
    for (instance, parameter) in clocks.unround() {
        defects.push(WiringDefect::RoundsOffACycle {
            instance: instance.clone(),
            parameter: parameter.clone(),
        });
    }
    // @Lists taken in rounds twice on one cycle found by the validator,IMPL_WIRING_ROUNDS_ONCE_ON_A_CYCLE,impl,[CREQ_VALIDATOR_ROUNDS_ONCE_ON_A_CYCLE],[DEC_ROUNDS_DECLARED_ON_THE_EACH_BINDING]
    for bindings in clocks.rounds_twice() {
        defects.push(WiringDefect::RoundsTwiceOnACycle {
            bindings: bindings.clone(),
        });
    }
    for unpaired in clocks.unpaired() {
        defects.push(WiringDefect::Unpaired(unpaired.clone()));
    }
    for unsound in clocks.unsound() {
        defects.push(WiringDefect::UnsoundAlternatives(unsound.clone()));
    }
    if defects.is_empty() {
        check_suppliers(definition, &clocks, defects);
    }
}

// --- tests -------------------------------------------------------------------
// Bare functions named after their test cases.

#[cfg(test)]
use crate::workflow::{
    DEFINITION_NAME, context_type, definition, ending_at, instance, node_type, supplying,
};
#[cfg(test)]
use proptest::collection::vec;
#[cfg(test)]
use proptest::prelude::*;

/// Definitions of every shape, sound and broken alike: node types that may or
/// may not be declared, bindings that may or may not resolve, parameters that
/// may or may not be declared or agree on a type, instance names that may be
/// shared, parameters that may be bound more than once, and nought, one or two
/// designated outputs that may or may not name an instance.
#[cfg(test)]
pub(crate) fn any_definition() -> impl Strategy<Value = WorkflowDefinition> {
    const CONTEXT_TYPES: [&str; 2] = ["note", "diff"];
    const PARAMETERS: [&str; 3] = ["p0", "p1", "q0"];
    // Calls to node types that may or may not be declared, and to one no
    // provider would accept as a tool's name, which is also declared nowhere.
    const CALLS: [&str; 4] = ["t0", "t2", "t9", "a.b"];

    let declarations = vec((0..=2usize, 0..=1usize, 0..2usize), 1..=3);
    // Per node: its type, its bindings, whether a
    // parameter may be bound more than once, and an earlier node whose name it
    // takes - an index at or past its own position keeps a name of its own.
    // @The range a shared name is drawn from,TRACE_WIRING_GENERATOR_RANGE,trace,[],[NOTE_WIRING_GENERATOR_RANGE]
    let nodes = vec(
        (
            0..4usize,
            vec((0..3usize, 0..5usize), 0..=3),
            any::<bool>(),
            0..10usize,
            vec(0..CALLS.len(), 0..=2),
        ),
        1..=4,
    );
    let designated = vec(0..5usize, 0..=2);

    (declarations, nodes, designated).prop_map(|(declarations, nodes, designated)| {
        let node_types: Vec<NodeType> = declarations
            .iter()
            .enumerate()
            .map(|(declared, &(required, globals, output))| {
                let required: Vec<(&str, &str)> = PARAMETERS[..required]
                    .iter()
                    .enumerate()
                    .map(|(p, &name)| (name, CONTEXT_TYPES[(declared + p) % 2]))
                    .collect();
                let read: Vec<&str> = ["policy"][..globals].to_vec();
                node_type(&format!("t{declared}"), &required, CONTEXT_TYPES[output])
                    .with_globals(&read)
            })
            .collect();

        // A node taking an earlier node's name shares it, with that node and
        // with any other that took it too.
        let mut names: Vec<String> = Vec::new();
        for (node, &(_, _, _, earlier, _)) in nodes.iter().enumerate() {
            let name = if earlier < node {
                names[earlier].clone()
            } else {
                format!("n{node}")
            };
            names.push(name);
        }

        let instances: Vec<NodeInstance> = nodes
            .iter()
            .zip(&names)
            .map(|((declared, bindings, repeats, _, calls), name)| {
                // A type index past the declarations names a type nobody
                // supplied; a source index past the instances names a node the
                // definition does not carry, and so may one naming a node whose
                // own name was taken from an earlier one.
                let declared = if *declared < declarations.len() {
                    format!("t{declared}")
                } else {
                    "not-supplied".to_owned()
                };
                let mut bound: Vec<(&str, String)> = Vec::new();
                for &(parameter, source) in bindings {
                    let parameter = PARAMETERS[parameter];
                    if !repeats && bound.iter().any(|(filled, _)| *filled == parameter) {
                        continue;
                    }
                    let source = if source < nodes.len() {
                        format!("n{source}")
                    } else {
                        "ghost".to_owned()
                    };
                    bound.push((parameter, source));
                }
                let bound: Vec<(&str, &str)> = bound
                    .iter()
                    .map(|(parameter, source)| (*parameter, source.as_str()))
                    .collect();
                let calls: Vec<&str> = calls.iter().map(|&call| CALLS[call]).collect();
                instance(name, &declared, &bound).with_calls(&calls)
            })
            .collect();

        let designated: Vec<String> = designated
            .iter()
            .map(|&output| {
                if output < nodes.len() {
                    format!("n{output}")
                } else {
                    "ghost".to_owned()
                }
            })
            .collect();
        let designated: Vec<&str> = designated.iter().map(String::as_str).collect();

        definition(node_types, instances, &designated)
    })
}

/// The defect a definition designating `designated` outputs must report.
#[cfg(test)]
fn signature_defect(designated: usize) -> WiringDefect {
    WiringDefect::SignatureOutputs {
        definition: DEFINITION_NAME.to_owned(),
        designated,
    }
}

/// A wire whose two ends declare different context types, as the report names
/// it.
#[cfg(test)]
fn disagreement(instance: &str, parameter: &str, expected: &str, produced: &str) -> WiringDefect {
    WiringDefect::ContextTypeDisagreement {
        instance: instance.to_owned(),
        parameter: parameter.to_owned(),
        expected: crate::workflow::context_type(expected),
        produced: crate::workflow::context_type(produced),
    }
}

/// A binding whose source resolves to nothing, as the report names it.
#[cfg(test)]
fn unresolved(instance: &str, parameter: &str, source: &str) -> WiringDefect {
    WiringDefect::UnresolvedInstance {
        instance: instance.to_owned(),
        parameter: parameter.to_owned(),
        unresolved: source.to_owned(),
    }
}

/// A binding to a parameter its instance's type does not declare, as the report
/// names it.
#[cfg(test)]
fn undeclared(instance: &str, parameter: &str) -> WiringDefect {
    WiringDefect::UndeclaredParameter {
        instance: instance.to_owned(),
        parameter: parameter.to_owned(),
    }
}

/// The one designated output naming no instance, as the report names it.
#[cfg(test)]
fn unresolved_output(output: &str) -> WiringDefect {
    WiringDefect::UnresolvedOutput {
        definition: DEFINITION_NAME.to_owned(),
        unresolved: output.to_owned(),
    }
}

/// A name several instances share, as the report names it.
#[cfg(test)]
fn shared(name: &str) -> WiringDefect {
    WiringDefect::RepeatedInstance {
        instance: name.to_owned(),
    }
}

/// A parameter bound more than once on one instance, as the report names it.
#[cfg(test)]
fn bound_twice(instance: &str, parameter: &str) -> WiringDefect {
    WiringDefect::RepeatedBinding {
        instance: instance.to_owned(),
        parameter: parameter.to_owned(),
    }
}

#[cfg(test)]
proptest! {
    /// One name the definition does not carry, bound by several parameters of
    /// several consumers. Each is its own wire to repoint.
    #[test]
    fn every_broken_wire_is_reported(consumers in vec(1..=3usize, 1..=3)) {
        let mut node_types = Vec::new();
        let mut instances = Vec::new();
        let mut expected = Vec::new();

        for (consumer, &parameters) in consumers.iter().enumerate() {
            let name = format!("c{consumer}");
            let declared_type = format!("t{consumer}");
            let parameter_names: Vec<String> = (0..parameters).map(|p| format!("p{p}")).collect();
            let declared: Vec<(&str, &str)> =
                parameter_names.iter().map(|p| (p.as_str(), "note")).collect();
            node_types.push(node_type(&declared_type, &declared, "note"));

            let bindings: Vec<(&str, &str)> = parameter_names
                .iter()
                .map(|p| (p.as_str(), "ghost"))
                .collect();
            instances.push(instance(&name, &declared_type, &bindings));

            for parameter in &parameter_names {
                expected.push(unresolved(&name, parameter, "ghost"));
            }
        }

        let report = validate_wiring(&definition(node_types, instances, &["c0"]));
        prop_assert_eq!(report, expected);
    }

    /// Each instance is of a type of its own declaring parameters and requested
    /// globals in any number, or of a type nobody supplied, and binds names from
    /// one pool: every name it could declare, names spelled like the globals, and
    /// names nothing declares. Only undeclared-parameter defects are compared.
    #[test]
    fn every_undeclared_parameter_is_reported(
        shapes in vec(
            (0..=2usize, 0..=2usize, any::<bool>(), vec(0..7usize, 0..=5)),
            1..=4,
        )
    ) {
        const POOL: [&str; 7] = ["r0", "r1", "o0", "o1", "g0", "g1", "stray"];
        let mut node_types = vec![node_type("source", &[], "note")];
        let mut instances = vec![instance("s", "source", &[])];
        let mut expected = Vec::new();

        for (node, (required, globals, supplied, picks)) in shapes.iter().enumerate() {
            let name = format!("n{node}");
            let required = &POOL[..*required];
            let declared_type = if *supplied {
                let typed = |names: &[&'static str]| -> Vec<(&str, &str)> {
                    names.iter().map(|&name| (name, "note")).collect()
                };
                let name = format!("t{node}");
                node_types.push(
                    node_type(&name, &typed(required), "note").with_globals(&POOL[4..4 + globals]),
                );
                name
            } else {
                "not-supplied".to_owned()
            };

            // Each name at most once, in the order first picked: a parameter
            // bound twice is another requirement's shape.
            let mut bound: Vec<&str> = Vec::new();
            for &pick in picks {
                if !bound.contains(&POOL[pick]) {
                    bound.push(POOL[pick]);
                }
            }
            for &parameter in &bound {
                if *supplied && !required.contains(&parameter) {
                    expected.push(undeclared(&name, parameter));
                }
            }
            let bindings: Vec<(&str, &str)> =
                bound.iter().map(|&parameter| (parameter, "s")).collect();
            instances.push(instance(&name, &declared_type, &bindings));
        }

        let report = validate_wiring(&definition(node_types, instances, &["s"]));
        let found: Vec<WiringDefect> = report
            .into_iter()
            .filter(|defect| matches!(defect, WiringDefect::UndeclaredParameter { .. }))
            .collect();
        prop_assert_eq!(found, expected);
    }

    /// One wire between two declared type names, the second derived from the
    /// first by each way a comparison gets loosened: the same name, upper-cased,
    /// with a leading or a trailing space, and with a character appended.
    #[test]
    fn type_names_compare_exactly(name in "[a-z]{1,6}", variation in 0..5usize) {
        let produced = match variation {
            0 => name.clone(),
            1 => name.to_ascii_uppercase(),
            2 => format!(" {name}"),
            3 => format!("{name} "),
            _ => format!("{name}x"),
        };

        let wired = definition(
            vec![
                node_type("source", &[], &produced),
                node_type("sink", &[("input", &name)], &name),
            ],
            vec![
                instance("a", "source", &[]),
                instance("b", "sink", &[("input", "a")]),
            ],
            &["b"],
        );
        let report = validate_wiring(&wired);

        if produced == name {
            prop_assert_eq!(report, Vec::new());
        } else {
            prop_assert_eq!(report, vec![disagreement("b", "input", &name, &produced)]);
        }
    }

    /// No defect is reported twice, and no place is named twice by defects of one
    /// class.
    #[test]
    fn no_defect_is_reported_twice(workflow in any_definition()) {
        let report = validate_wiring(&workflow);

        for (position, defect) in report.iter().enumerate() {
            for other in &report[position + 1..] {
                prop_assert_ne!(defect, other, "the same defect twice");

                let same_class = std::mem::discriminant(defect) == std::mem::discriminant(other);
                let same_place = defect.instance() == other.instance()
                    && defect.parameter() == other.parameter()
                    && defect.call() == other.call();
                prop_assert!(
                    !(same_class && same_place),
                    "one place named twice by one class: {:?} and {:?}",
                    defect,
                    other
                );
            }
        }
    }

    /// The control: generated sound definitions, each holding a cycle of two
    /// nodes a first context starts, an unbound global, an output bound by
    /// several parameters, and an instance whose parameter nothing binds, are
    /// reported clean.
    #[test]
    fn well_formed_definitions_pass(workflow in well_formed_definition()) {
        prop_assert_eq!(validate_wiring(&workflow), Vec::new());
    }
}

/// Definitions that are well formed by construction, varying in what is wired
/// on top of a skeleton carrying every legal shape a strict validator refuses.
#[cfg(test)]
pub(crate) fn well_formed_definition() -> impl Strategy<Value = WorkflowDefinition> {
    vec(0..2usize, 0..=3).prop_map(|extras| {
        let node_types = vec![
            node_type("seed_note", &[], "note"),
            node_type("seed_diff", &[], "diff"),
            node_type("pass_note", &[("input", "note")], "note"),
            node_type("pass_diff", &[("input", "diff")], "diff"),
            node_type("lenient", &[], "note").with_globals(&["policy"]),
            node_type("ruled", &[], "note").with_globals(&["policy", "diff"]),
        ];

        let mut instances = vec![
            // One reading a global an instance after it supplies and one the run is given.
            instance("ruled", "ruled", &[]),
            instance("seed", "seed_note", &[]),
            instance("seed_diff", "seed_diff", &[]),
            // A parameter nothing binds, which is the workflow's own.
            instance("given", "pass_note", &[]),
            // One output bound by several parameters.
            instance("fan_x", "pass_note", &[("input", "seed")]),
            instance("fan_y", "pass_note", &[("input", "seed")]),
            // A declared global no instance supplies - and calls, one of them
            // listed twice, to node types it carries.
            instance("lax", "lenient", &[]).with_calls(&["pass_note", "seed_diff", "pass_note"]),
            // A cycle of two nothing outside it feeds, one binding on it
            // declaring its first context. It is ready on every pass, so it
            // comes after the designated output, which a run offers first.
            instance("loop_a", "pass_note", &[("input", "loop_b")]).first("input", ""),
            instance("loop_b", "pass_note", &[("input", "loop_a")]),
        ];

        for (extra, &kind) in extras.iter().enumerate() {
            instances.push(match kind {
                0 => instance(&format!("x{extra}"), "pass_note", &[("input", "seed")]),
                _ => instance(&format!("x{extra}"), "pass_diff", &[("input", "seed_diff")]),
            });
        }

        supplying(
            definition(node_types, instances, &["fan_x"]),
            &[("diff", "seed_diff")],
        )
    })
}

#[test]
fn all_four_classes_reported() {
    let types = vec![
        node_type("source", &[], "note"),
        node_type("differ", &[], "diff"),
        node_type("pair", &[("left", "note"), ("right", "note")], "note"),
        node_type("sink", &[("input", "note")], "note"),
    ];
    let instances = vec![
        instance("a", "differ", &[]),
        // Two defects on one instance: a binding to a parameter its type does
        // not declare and a wire whose ends disagree.
        instance("b", "pair", &[("left", "a"), ("centre", "a")]),
        instance("c", "sink", &[("input", "ghost")]),
    ];
    // And no designated output, so a validator refusing the definition for its
    // signature before examining any wiring reports one rather than four.
    let broken = definition(types, instances, &[]);

    assert_eq!(
        validate_wiring(&broken),
        vec![
            disagreement("b", "left", "note", "diff"),
            undeclared("b", "centre"),
            unresolved("c", "input", "ghost"),
            signature_defect(0),
        ]
    );
}

#[test]
fn malformed_definition_still_reports() {
    let types = vec![
        node_type("source", &[], "note"),
        node_type("sink", &[("input", "note")], "note"),
    ];

    let malformed = [
        // Two node types sharing one name within the definition.
        definition(
            vec![
                node_type("source", &[], "note"),
                node_type("sink", &[("input", "note")], "note"),
                node_type("sink", &[("other", "diff")], "diff"),
            ],
            vec![
                instance("a", "source", &[]),
                instance("b", "sink", &[("input", "a")]),
            ],
            &["b"],
        ),
        // A binding naming an empty instance name.
        definition(
            types.clone(),
            vec![instance("b", "sink", &[("input", "")])],
            &["b"],
        ),
        // Node types the definition has no instances of.
        definition(types, Vec::new(), &[]),
    ];

    for workflow in &malformed {
        // Returning a report whose every defect says something is the whole
        // assertion.
        for defect in validate_wiring(workflow) {
            assert!(!defect.to_string().is_empty(), "{defect:?} says nothing");
        }
    }
}

#[test]
fn type_disagreement_is_reported() {
    let crossed = definition(
        vec![
            node_type("differ", &[], "diff"),
            node_type("summarise", &[("input", "summary")], "summary"),
        ],
        vec![
            instance("a", "differ", &[]),
            instance("b", "summarise", &[("input", "a")]),
        ],
        &["b"],
    );

    // Both names are asserted on.
    assert_eq!(
        validate_wiring(&crossed),
        vec![disagreement("b", "input", "summary", "diff")]
    );
}

#[test]
fn agreeing_wires_pass() {
    let fanned = definition(
        vec![
            // One context type declared on two different node types.
            node_type("source", &[], "note"),
            node_type("pair", &[("left", "note"), ("right", "note")], "note"),
        ],
        vec![
            instance("a", "source", &[]),
            // One output bound by several parameters, and by several
            // instances.
            instance("b", "pair", &[("left", "a"), ("right", "a")]),
            instance("c", "pair", &[("left", "a"), ("right", "b")]),
        ],
        &["c"],
    );

    assert_eq!(validate_wiring(&fanned), Vec::new());
}

#[test]
fn degenerate_declarations_pass() {
    let types = vec![
        // A global that no binding carries.
        node_type("lenient", &[], "note").with_globals(&["policy"]),
        // A type declaring no parameters at all.
        node_type("bare", &[], "note"),
        // Parameters nothing binds, which the run is given when it starts.
        node_type("taking", &[("first", "note"), ("second", "note")], "note"),
    ];
    let instances = vec![
        instance("a", "lenient", &[]),
        instance("b", "bare", &[]),
        instance("c", "taking", &[]),
        instance("d", "taking", &[("first", "b")]),
    ];

    assert_eq!(
        validate_wiring(&definition(types, instances, &["a"])),
        Vec::new()
    );
}

#[test]
fn binding_to_missing_instance_is_reported() {
    let broken = definition(
        vec![node_type("sink", &[("input", "note")], "note")],
        vec![instance("b", "sink", &[("input", "renamed")])],
        &["b"],
    );

    // Nothing but the wire to nowhere is reported.
    assert_eq!(
        validate_wiring(&broken),
        vec![unresolved("b", "input", "renamed")]
    );
}

#[test]
fn instance_of_missing_type_is_reported() {
    let types = vec![node_type("sink", &[("input", "note")], "note")];
    let instances = vec![
        // Of a type nobody supplied, and carrying a broken wire of its own.
        instance("a", "not-supplied", &[("whatever", "ghost")]),
        // Fed by it: its producer has no declared output type at all.
        instance("b", "sink", &[("input", "a")]),
        instance("c", "sink", &[("input", "gone")]),
    ];
    let report = validate_wiring(&definition(types, instances, &["b"]));

    // Nothing else about that instance is reported, and c's own defect is in the
    // same report.
    assert_eq!(
        report,
        vec![
            WiringDefect::UnresolvedNodeType {
                instance: "a".to_owned(),
                unresolved: "not-supplied".to_owned(),
            },
            unresolved("c", "input", "gone"),
        ]
    );
}

#[test]
fn cycle_unstarted_reported() {
    let types = vec![
        node_type("source", &[], "note"),
        node_type("pass", &[("input", "note")], "note"),
        node_type(
            "draft",
            &[
                ("brief", "note"),
                ("previous", "note"),
                ("feedback", "note"),
            ],
            "note",
        ),
        node_type("route", &[("draft", "note")], "note").routing(),
    ];
    let cycle = |instances: &[&str]| WiringDefect::CycleUnstarted {
        instances: instances.iter().map(|&name| name.to_owned()).collect(),
    };
    // A review loop: the drafter reads the router's input back twice.
    let review = |previous: Option<&str>, feedback: Option<&str>| {
        let mut drafter = instance("d", "draft", &[("brief", "b")])
            .taking("feedback", "r", "draft")
            .taking("previous", "r", "draft");
        drafter.bindings[1].first = feedback.map(str::to_owned);
        drafter.bindings[2].first = previous.map(str::to_owned);
        definition(
            types.clone(),
            vec![
                instance("b", "source", &[]),
                drafter,
                instance("r", "route", &[("draft", "d")])
                    .branching(&[("again", &["d"]), ("done", &["out"])]),
                instance("out", "pass", &[]).taking("input", "r", "draft"),
            ],
            &["out"],
        )
    };

    // Each edge back declaring a first context: sound.
    assert_eq!(validate_wiring(&review(Some(""), Some(""))), Vec::new());
    // Neither, or only one of the two: the drafter and the router form a cycle
    // the other edge back closes, reported once with both.
    for (previous, feedback) in [(None, None), (Some(""), None), (None, Some(""))] {
        assert_eq!(
            validate_wiring(&review(previous, feedback)),
            vec![cycle(&["d", "r"])],
            "{previous:?} {feedback:?}"
        );
    }

    // A cycle of two no router is on, and an instance reading its own output,
    // each reported once, and an instance reading from one not reported.
    let plain = definition(
        types.clone(),
        vec![
            instance("x", "pass", &[("input", "y")]),
            instance("y", "pass", &[("input", "x")]),
            instance("z", "pass", &[("input", "z")]),
            instance("w", "pass", &[("input", "x")]),
        ],
        &["w"],
    );
    let report = validate_wiring(&plain);
    assert_eq!(report, vec![cycle(&["x", "y"]), cycle(&["z"])]);
    assert_eq!(report[0].instance(), Some("x"));
    assert_eq!(report[0].parameter(), None);
    assert_eq!(
        report[0].to_string(),
        "the nodes 'x', 'y' form a cycle no binding on which declares a first context, so none of them can ever run"
    );
    assert_eq!(
        report[1].to_string(),
        "the node 'z' reads its own output and its binding declares no first context, so it can never run"
    );

    // Not asked of a definition carrying another defect: its bindings may not
    // resolve.
    let mut broken = plain.clone();
    broken.instances[3].bindings[0].source = "gone".to_owned();
    assert_eq!(
        validate_wiring(&broken),
        vec![unresolved("w", "input", "gone")]
    );
}

#[test]
fn unpaired_reported() {
    let types = vec![
        node_type("source", &[], "note"),
        node_type("pass", &[("input", "note")], "note"),
        node_type("pair", &[("left", "note"), ("right", "note")], "note"),
        node_type("draft", &[("brief", "note"), ("feedback", "note")], "note"),
        node_type("route", &[("draft", "note")], "note").routing(),
    ];
    // A join of two branches no route takes together, and the same join of two
    // a route does take together.
    let joining = |left_too: &[&str]| {
        let mut back = vec!["d", "y"];
        back.extend_from_slice(left_too);
        definition(
            types.clone(),
            vec![
                instance("b", "source", &[]),
                instance("d", "draft", &[("brief", "b")])
                    .taking("feedback", "r", "draft")
                    .first("feedback", ""),
                instance("r", "route", &[("draft", "d")])
                    .branching(&[("back", &back), ("on", &["z"])]),
                instance("y", "pass", &[]).taking("input", "r", "draft"),
                instance("z", "pass", &[]).taking("input", "r", "draft"),
                instance("j", "pair", &[("left", "y"), ("right", "z")]),
            ],
            &["j"],
        )
    };
    let report = validate_wiring(&joining(&[]));
    assert_eq!(report.len(), 1, "{report:?}");
    let WiringDefect::Unpaired(unpaired) = &report[0] else {
        panic!("the join reported as unpaired: {report:?}")
    };
    assert_eq!(unpaired.instance, "j");
    assert_eq!(report[0].instance(), Some("j"));
    assert!(
        report[0]
            .to_string()
            .starts_with("the inputs of 'j' come on passes no one of which encloses the others"),
        "{}",
        report[0]
    );

    // The control: the two on branches one route can take together.
    let mut together = joining(&[]);
    together.instances[2] = instance("r", "route", &[("draft", "d")])
        .branching(&[("back", &["d", "y", "z"]), ("on", &["z"])]);
    assert_eq!(validate_wiring(&together), Vec::new());
}

/// Every instance `workflow` reports as unpaired, with each input's
/// parameter and passes, or a panic naming any other defect.
#[cfg(test)]
fn unpaired_in(workflow: &WorkflowDefinition) -> Vec<crate::Unpaired> {
    validate_wiring(workflow)
        .into_iter()
        .map(|defect| match defect {
            WiringDefect::Unpaired(unpaired) => unpaired,
            other => panic!("expected only inputs sharing no pass, got {other}"),
        })
        .collect()
}

#[test]
fn loops_composed_in_one_graph_reported() {
    let types = vec![
        node_type("list", &[], "note"),
        node_type("pick", &[("list", "note"), ("sofar", "note")], "note"),
        node_type("attempt", &[("item", "note"), ("tried", "note")], "note"),
        node_type("imore", &[("tried", "note")], "note").routing(),
        node_type("result", &[("tried", "note")], "note"),
        node_type("gather", &[("sofar", "note"), ("result", "note")], "note"),
        node_type("omore", &[("list", "note"), ("sofar", "note")], "note").routing(),
        node_type("out", &[("sofar", "note")], "note"),
    ];
    // A loop over the lines of a list: the next line, the results so far, and
    // the router going round while a line is left; `done` after it.
    let list_loop = |done: &[&str]| {
        vec![
            instance("list", "list", &[]),
            instance("pick", "pick", &[("list", "list")])
                .taking("sofar", "omore", "sofar")
                .first("sofar", ""),
            instance("gather", "gather", &[("result", "pick")])
                .taking("sofar", "omore", "sofar")
                .first("sofar", ""),
            instance("omore", "omore", &[("list", "list"), ("sofar", "gather")])
                .branching(&[("again", &["pick", "gather"]), ("done", done)]),
        ]
    };
    // Two attempts at what `item` names, its router first among them.
    let attempts = |item: &str| {
        vec![
            instance("imore", "imore", &[("tried", "attempt")])
                .branching(&[("again", &["attempt"]), ("done", &["result"])]),
            instance("attempt", "attempt", &[("item", item)])
                .taking("tried", "imore", "tried")
                .first("tried", ""),
            instance("result", "result", &[]).taking("tried", "imore", "tried"),
        ]
    };

    // A loop inside a loop: the attempts at each picked line.
    let mut nested = list_loop(&["out"]);
    nested.extend(attempts("pick"));
    nested[2] = instance("gather", "gather", &[("result", "result")])
        .taking("sofar", "omore", "sofar")
        .first("sofar", "");
    nested.push(instance("out", "out", &[]).taking("sofar", "omore", "sofar"));
    let report = validate_wiring(&definition(types.clone(), nested, &["out"]));
    assert_eq!(report.len(), 1, "{report:?}");
    assert_eq!(
        report[0].to_string(),
        "the inputs of 'attempt' come on passes no one of which encloses the others, so no \
         activation of it could be given one pass's contexts: 'item' on a first context \
         declared, then the passes on which 'omore' takes 'again', 'tried' on a first context \
         declared, then the passes on which 'imore' takes 'again'"
    );

    // A loop over what an earlier loop made, read when that loop is done.
    let mut after = list_loop(&["bpick", "bmore"]);
    after.extend([
        instance("bpick", "pick", &[])
            .taking("list", "omore", "sofar")
            .taking("sofar", "bmore", "sofar")
            .first("sofar", ""),
        instance("bgather", "gather", &[("result", "bpick")])
            .taking("sofar", "bmore", "sofar")
            .first("sofar", ""),
        instance("bmore", "omore", &[("sofar", "bgather")])
            .taking("list", "omore", "sofar")
            .branching(&[("again", &["bpick", "bgather"]), ("done", &["out"])]),
        instance("out", "out", &[]).taking("sofar", "bmore", "sofar"),
    ]);
    let found = unpaired_in(&definition(types.clone(), after, &["out"]));
    assert!(
        found
            .iter()
            .all(|unpaired| ["bpick", "bgather", "bmore"].contains(&unpaired.instance.as_str())),
        "{found:?}"
    );
    let bpick = found
        .iter()
        .find(|unpaired| unpaired.instance == "bpick")
        .unwrap_or_else(|| panic!("the second loop's first instance reported: {found:?}"));
    assert_eq!(
        bpick.inputs,
        [
            (
                "list".to_owned(),
                "the passes on which 'omore' takes 'done'".to_owned()
            ),
            (
                "sofar".to_owned(),
                "a first context declared, then the passes on which 'bmore' takes 'again'"
                    .to_owned()
            ),
        ]
    );

    // Two loops over one list beside each other, their results joined.
    let mut beside = list_loop(&["both"]);
    beside.extend([
        instance("bpick", "pick", &[("list", "list")])
            .taking("sofar", "bmore", "sofar")
            .first("sofar", ""),
        instance("bgather", "gather", &[("result", "bpick")])
            .taking("sofar", "bmore", "sofar")
            .first("sofar", ""),
        instance("bmore", "omore", &[("list", "list"), ("sofar", "bgather")])
            .branching(&[("again", &["bpick", "bgather"]), ("done", &["both"])]),
        instance("both", "gather", &[])
            .taking("sofar", "omore", "sofar")
            .taking("result", "bmore", "sofar"),
    ]);
    let found = unpaired_in(&definition(types.clone(), beside, &["both"]));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].instance, "both");
    assert_eq!(
        found[0].inputs,
        [
            (
                "sofar".to_owned(),
                "the passes on which 'omore' takes 'done'".to_owned()
            ),
            (
                "result".to_owned(),
                "the passes on which 'bmore' takes 'done'".to_owned()
            ),
        ]
    );

    // The controls: each loop alone, the list loop and the attempts at a
    // line given once, carries no defect.
    let mut alone = list_loop(&["out"]);
    alone.push(instance("out", "out", &[]).taking("sofar", "omore", "sofar"));
    assert_eq!(
        validate_wiring(&definition(types.clone(), alone, &["out"])),
        Vec::new()
    );
    let mut once = vec![instance("list", "list", &[])];
    once.extend(attempts("list"));
    assert_eq!(
        validate_wiring(&definition(types, once, &["result"])),
        Vec::new()
    );
}

#[cfg(test)]
use crate::clock::{AlternativesFault, UnsoundAlternatives};

/// A router `r` given `b`'s output, declaring `branches`, `y` and `n` each
/// taking its input, then whatever `more` adds; `j` is designated.
#[cfg(test)]
fn meeting(branches: &[(&str, &[&str])], more: Vec<NodeInstance>) -> WorkflowDefinition {
    let types = vec![
        node_type("source", &[], "note"),
        node_type("pass", &[("input", "note")], "note"),
        node_type("other", &[("input", "note")], "diff"),
        node_type("route", &[("draft", "note")], "note").routing(),
    ];
    let mut instances = vec![
        instance("b", "source", &[]),
        instance("r", "route", &[("draft", "b")]).branching(branches),
        instance("y", "pass", &[]).taking("input", "r", "draft"),
        instance("n", "pass", &[]).taking("input", "r", "draft"),
    ];
    instances.extend(more);
    definition(types, instances, &["j"])
}

/// The node `j` reading `sources` as alternatives for `input`.
#[cfg(test)]
fn joined(sources: &[(&str, Option<&str>)]) -> NodeInstance {
    instance("j", "pass", &[]).either("input", sources)
}

/// The defect of `j`'s `input` naming `sources`, each with its passes, as
/// alternatives that are not, for `fault`.
#[cfg(test)]
fn unsound(sources: &[(&str, &str)], fault: AlternativesFault) -> WiringDefect {
    WiringDefect::UnsoundAlternatives(UnsoundAlternatives {
        instance: "j".to_owned(),
        parameter: "input".to_owned(),
        sources: sources
            .iter()
            .map(|&(source, passes)| (source.to_owned(), passes.to_owned()))
            .collect(),
        fault,
    })
}

#[test]
fn unsound_alternatives_reported() {
    let on =
        |router: &str, branch: &str| format!("the passes on which '{router}' takes '{branch}'");
    let yes = on("r", "yes");
    // The control: one source on each branch of one router.
    let sound = meeting(
        &[("yes", &["y"]), ("no", &["n"])],
        vec![joined(&[("y", None), ("n", None)])],
    );
    assert_eq!(validate_wiring(&sound), Vec::new());

    // Two sources one branch names.
    let shared = meeting(
        &[("yes", &["y", "n"])],
        vec![joined(&[("y", None), ("n", None)])],
    );
    let report = validate_wiring(&shared);
    assert_eq!(
        report,
        [unsound(
            &[("'y'", &yes), ("'n'", &yes)],
            AlternativesFault::SharedPass
        )]
    );
    assert_eq!(report[0].instance(), Some("j"));
    assert_eq!(report[0].parameter(), Some("input"));

    // The same source twice.
    let twice = meeting(
        &[("yes", &["y"]), ("no", &["n"])],
        vec![joined(&[("y", None), ("y", None)])],
    );
    assert_eq!(
        validate_wiring(&twice),
        [unsound(
            &[("'y'", &yes), ("'y'", &yes)],
            AlternativesFault::SharedPass
        )]
    );

    // A source made on the run's one pass, which encloses every branch.
    let once = meeting(
        &[("yes", &["y"]), ("no", &["n"])],
        vec![joined(&[("y", None), ("b", None)])],
    );
    assert_eq!(
        validate_wiring(&once),
        [unsound(
            &[("'y'", &yes), ("'b'", "the run's one pass")],
            AlternativesFault::NoCommonRouter
        )]
    );

    // Sources under two routers side by side.
    let beside = meeting(
        &[("yes", &["y"]), ("no", &["n"])],
        vec![
            instance("r2", "route", &[("draft", "b")]).branching(&[("only", &["w"])]),
            instance("w", "pass", &[]).taking("input", "r2", "draft"),
            joined(&[("y", None), ("w", None)]),
        ],
    );
    assert_eq!(
        validate_wiring(&beside),
        [unsound(
            &[("'y'", &yes), ("'w'", &on("r2", "only"))],
            AlternativesFault::NoCommonRouter
        )]
    );

    // A router inside a branch, its sources beside one on that same branch.
    let inner = |branches: &[(&str, &[&str])],
                 outer: &[(&str, &[&str])],
                 sources: &[(&str, Option<&str>)]| {
        meeting(
            outer,
            vec![
                instance("r2", "route", &[])
                    .taking("draft", "r", "draft")
                    .branching(branches),
                instance("w", "pass", &[]).taking("input", "r2", "draft"),
                instance("v", "pass", &[]).taking("input", "r2", "draft"),
                joined(sources),
            ],
        )
    };
    let beneath = inner(
        &[("a", &["w"]), ("c", &["v"])],
        &[("yes", &["y", "r2"]), ("no", &["n"])],
        &[("y", None), ("w", None)],
    );
    assert_eq!(
        validate_wiring(&beneath),
        [unsound(
            &[("'y'", &yes), ("'w'", &on("r2", "a"))],
            AlternativesFault::SharedPass
        )]
    );

    // A branch of the router inside that makes none of them.
    let gap = inner(
        &[("a", &["w"]), ("c", &["v"])],
        &[("yes", &["y"]), ("no", &["r2", "n"])],
        &[("y", None), ("w", None)],
    );
    let report = validate_wiring(&gap);
    assert_eq!(
        report,
        [unsound(
            &[("'y'", &yes), ("'w'", &on("r2", "a"))],
            AlternativesFault::BranchWithoutSource {
                router: "r2".to_owned(),
                branch: "c".to_owned(),
            }
        )]
    );
    assert_eq!(
        report[0].to_string(),
        "'input' of the node 'j' is given whichever of its sources was made on a pass, and the branch 'c' of the router 'r2' makes none of them: 'y' on the passes on which 'r' takes 'yes', 'w' on the passes on which 'r2' takes 'a'"
    );
    // The controls: that branch's source named too, or the branch naming no
    // instance, which no route can take.
    let covered = inner(
        &[("a", &["w"]), ("c", &["v"])],
        &[("yes", &["y"]), ("no", &["r2", "n"])],
        &[("y", None), ("w", None), ("v", None)],
    );
    assert_eq!(validate_wiring(&covered), Vec::new());
    let empty = meeting(
        &[("yes", &["y"]), ("no", &["r2", "n"])],
        vec![
            instance("r2", "route", &[])
                .taking("draft", "r", "draft")
                .branching(&[("a", &["w"]), ("none", &[])]),
            instance("w", "pass", &[]).taking("input", "r2", "draft"),
            joined(&[("y", None), ("w", None)]),
        ],
    );
    assert_eq!(validate_wiring(&empty), Vec::new());

    // A router's input taken on the branch naming the node itself.
    let routed = meeting(
        &[("yes", &["y"]), ("no", &["n", "j"])],
        vec![joined(&[("y", None), ("r", Some("draft"))])],
    );
    assert_eq!(validate_wiring(&routed), Vec::new());

    // A source on a loop's passes: on every one of them, whichever branch the
    // router takes.
    let looping = meeting(
        &[("yes", &["y"]), ("no", &["n"])],
        vec![
            instance("x", "pass", &[("input", "x")]).first("input", ""),
            joined(&[("y", None), ("x", None)]),
        ],
    );
    assert_eq!(
        validate_wiring(&looping),
        [unsound(
            &[
                ("'y'", &yes),
                ("'x'", "the passes of the cycle through 'x'")
            ],
            AlternativesFault::NoCommonRouter
        )]
    );
    // The node itself on the loop its source is on.
    let around = meeting(
        &[("yes", &["y"]), ("no", &["n"])],
        vec![
            instance("x", "pass", &[("input", "j")]).first("input", ""),
            joined(&[("x", None), ("y", None)]),
        ],
    );
    let report = validate_wiring(&around);
    assert!(
        matches!(
            report.as_slice(),
            [WiringDefect::UnsoundAlternatives(UnsoundAlternatives {
                fault: AlternativesFault::NoCommonRouter,
                ..
            })]
        ),
        "{report:?}"
    );

    // A first context declared beside alternatives, which a document cannot
    // write: reported rather than dropped.
    let mut first = sound.clone();
    first.instances[4] = first.instances[4].clone().first("input", "");
    assert_eq!(
        validate_wiring(&first),
        [unsound(
            &[("'y'", &yes), ("'n'", &on("r", "no"))],
            AlternativesFault::FirstDeclared
        )]
    );

    // A source no pass reaches: the cycle is reported, and nothing about the
    // alternatives.
    let stalled = meeting(
        &[("yes", &["y"]), ("no", &["n"])],
        vec![
            instance("x", "pass", &[("input", "x")]),
            joined(&[("y", None), ("x", None)]),
        ],
    );
    assert_eq!(
        validate_wiring(&stalled),
        [WiringDefect::CycleUnstarted {
            instances: vec!["x".to_owned()]
        }]
    );
}

#[test]
fn alternative_sources_checked() {
    // Each source is checked as a binding naming it alone would be, and the
    // alternatives are not asked of a definition with a wire broken.
    let ghost = meeting(
        &[("yes", &["y"]), ("no", &["n"])],
        vec![joined(&[("y", None), ("ghost", None)])],
    );
    assert_eq!(validate_wiring(&ghost), [unresolved("j", "input", "ghost")]);

    let crossed = meeting(
        &[("yes", &["y"]), ("no", &["o", "n"])],
        vec![
            instance("o", "other", &[]).taking("input", "r", "draft"),
            joined(&[("y", None), ("o", None)]),
        ],
    );
    assert_eq!(
        validate_wiring(&crossed),
        [disagreement("j", "input", "note", "diff")]
    );

    let output = meeting(
        &[("yes", &["y"]), ("no", &["n", "j"])],
        vec![joined(&[("y", None), ("r", None)])],
    );
    assert_eq!(
        validate_wiring(&output),
        [WiringDefect::RouterOutputTaken {
            instance: "j".to_owned(),
            parameter: "input".to_owned(),
            router: "r".to_owned(),
        }]
    );

    let undeclared = meeting(
        &[("yes", &["y"]), ("no", &["n", "j"])],
        vec![joined(&[("y", None), ("r", Some("nosuch"))])],
    );
    assert_eq!(
        validate_wiring(&undeclared),
        [no_such_input("j", "input", "r", "nosuch")]
    );
}

#[test]
fn alternatives_are_edges() {
    // An edge out of the router that only a later source makes: its branches
    // must name the node.
    let unnamed = meeting(
        &[("yes", &["y"]), ("no", &["n"])],
        vec![joined(&[("y", None), ("r", Some("draft"))])],
    );
    assert_eq!(
        validate_wiring(&unnamed),
        [WiringDefect::InstanceInNoBranch {
            instance: "r".to_owned(),
            entered: "j".to_owned(),
        }]
    );

    // A cycle only a later source closes, no binding on it declaring a first
    // context.
    let cycle = meeting(
        &[("yes", &["y"]), ("no", &["n"])],
        vec![
            joined(&[("y", None), ("x", None)]),
            instance("x", "pass", &[("input", "j")]),
        ],
    );
    assert_eq!(
        validate_wiring(&cycle),
        [WiringDefect::CycleUnstarted {
            instances: vec!["j".to_owned(), "x".to_owned()]
        }]
    );
}

#[cfg(test)]
#[test]
fn alternatives_taken_part_by_part_unfit() {
    // Sound alternatives, one on each branch, taken part by part: whichever was
    // made is no node's own output to go through, and the binding is unfit.
    let branches: &[(&str, &[&str])] = &[("yes", &["y"]), ("no", &["n"])];
    let each = meeting(
        branches,
        vec![joined(&[("y", None), ("n", None)]).each("input")],
    );
    assert_eq!(
        validate_wiring(&each),
        [WiringDefect::EachUnfit {
            instance: "j".to_owned(),
            parameter: "input".to_owned(),
        }]
    );
    // The control: the same alternatives taken whole.
    let whole = meeting(branches, vec![joined(&[("y", None), ("n", None)])]);
    assert_eq!(validate_wiring(&whole), Vec::new());
}

#[test]
fn self_binding_and_shared_types_pass() {
    // A binding from an instance to itself declaring its first context: a
    // cycle of length one, and legal.
    let looping = definition(
        vec![node_type("pass", &[("input", "note")], "note")],
        vec![instance("a", "pass", &[("input", "a")]).first("input", "")],
        &["a"],
    );
    assert_eq!(validate_wiring(&looping), Vec::new());

    // Two instances of one node type, which share a declaration and nothing
    // else.
    let shared = definition(
        vec![
            node_type("source", &[], "note"),
            node_type("pass", &[("input", "note")], "note"),
        ],
        vec![
            instance("a", "source", &[]),
            instance("b", "pass", &[("input", "a")]),
            instance("c", "pass", &[("input", "a")]),
        ],
        &["b"],
    );
    assert_eq!(validate_wiring(&shared), Vec::new());
}

#[test]
fn signature_without_one_output_is_reported() {
    // Wiring that is sound on both sides of the signature, so the signature
    // defect is the whole report rather than one defect among several.
    let types = vec![
        node_type("source", &[], "note"),
        node_type("sink", &[("input", "note")], "note"),
    ];
    let instances = vec![
        instance("a", "source", &[]),
        instance("b", "sink", &[("input", "a")]),
    ];

    let none = definition(types.clone(), instances.clone(), &[]);
    assert_eq!(validate_wiring(&none), vec![signature_defect(0)]);

    // Asserted separately, and this is the half a check written as "is the
    // output missing" passes: a workflow with two results has no declared one.
    let two = definition(types, instances, &["a", "b"]);
    assert_eq!(validate_wiring(&two), vec![signature_defect(2)]);
}

#[test]
fn legal_signatures_pass() {
    // A workflow whose every parameter is bound, which is legal.
    let closed = definition(
        vec![node_type("source", &[], "note")],
        vec![instance("a", "source", &[])],
        &["a"],
    );
    assert_eq!(validate_wiring(&closed), Vec::new());

    // A designated output whose node also feeds another node, the ordinary shape
    // of a loop.
    let feeding = definition(
        vec![
            node_type("source", &[], "note"),
            node_type("pass", &[("input", "note")], "note"),
        ],
        vec![
            instance("a", "source", &[]),
            instance("b", "pass", &[("input", "a")]),
            instance("c", "pass", &[("input", "b")]),
        ],
        &["b"],
    );
    assert_eq!(validate_wiring(&feeding), Vec::new());
}

#[test]
fn undeclared_parameter_is_reported() {
    let types = vec![
        node_type("source", &[], "note"),
        node_type("differ", &[], "diff"),
        node_type("lenient", &[("input", "note")], "note").with_globals(&["policy"]),
    ];
    let instances = vec![
        instance("a", "source", &[]),
        // What the undeclared bindings are wired from: an output no declared
        // parameter shares.
        instance("z", "differ", &[]),
        // A name no parameter has, and a binding spelled like the requested
        // global. Nothing else about b is wrong.
        instance(
            "b",
            "lenient",
            &[("input", "a"), ("hnit", "z"), ("policy", "z")],
        ),
        // A typo of the required parameter.
        instance("c", "lenient", &[("inptu", "z")]),
        // An undeclared parameter wired from an instance that is not there.
        instance("d", "lenient", &[("input", "a"), ("stray", "ghost")]),
    ];

    // c and d are the two where one defect hides another.
    assert_eq!(
        validate_wiring(&definition(types, instances, &["b"])),
        vec![
            undeclared("b", "hnit"),
            undeclared("b", "policy"),
            undeclared("c", "inptu"),
            undeclared("d", "stray"),
            unresolved("d", "stray", "ghost"),
        ]
    );
}

#[test]
fn declared_parameters_pass() {
    // Both parameters bound, each to a source of its type.
    let fed = definition(
        vec![
            node_type("source", &[], "note"),
            node_type("lenient", &[("input", "note"), ("hint", "note")], "note"),
        ],
        vec![
            instance("a", "source", &[]),
            instance("b", "lenient", &[("input", "a"), ("hint", "a")]),
        ],
        &["b"],
    );
    assert_eq!(validate_wiring(&fed), Vec::new());
}

#[test]
fn output_naming_nothing_is_reported() {
    let types = vec![
        node_type("source", &[], "note"),
        node_type("sink", &[("input", "note")], "note"),
    ];
    let instances = vec![
        instance("a", "source", &[]),
        instance("b", "sink", &[("input", "a")]),
    ];

    // Sound wiring and one designation, so a count finds nothing wrong: the
    // defect is the name, and it is echoed rather than counted as nought.
    let renamed = definition(types.clone(), instances.clone(), &["nowhere"]);
    assert_eq!(
        validate_wiring(&renamed),
        vec![unresolved_output("nowhere")]
    );

    // Two designations are refused for being two, and neither is resolved:
    // resolving each would name the definition once per name.
    let one_of_two = definition(types.clone(), instances.clone(), &["nowhere", "b"]);
    assert_eq!(validate_wiring(&one_of_two), vec![signature_defect(2)]);
    let neither = definition(types, instances, &["nowhere", "elsewhere"]);
    assert_eq!(validate_wiring(&neither), vec![signature_defect(2)]);
}

#[test]
fn resolving_outputs_pass() {
    // An output naming an instance with a parameter nothing binds.
    let entered = definition(
        vec![node_type("pass", &[("input", "note")], "note")],
        vec![instance("start", "pass", &[])],
        &["start"],
    );
    assert_eq!(validate_wiring(&entered), Vec::new());

    // An output naming an instance whose name is not its type's.
    let named_apart = definition(
        vec![
            node_type("source", &[], "note"),
            node_type("sink", &[("input", "note")], "note"),
        ],
        vec![
            instance("fetch", "source", &[]),
            instance("result", "sink", &[("input", "fetch")]),
        ],
        &["result"],
    );
    assert_eq!(validate_wiring(&named_apart), Vec::new());
}

#[test]
fn shared_instance_name_is_reported() {
    let types = vec![
        node_type("source", &[], "note"),
        node_type("differ", &[], "diff"),
        node_type("sink", &[("input", "note")], "note"),
    ];
    // Four instances named a, of the types given: two producing different
    // context types, one with a required parameter nothing binds, one of a type
    // nobody supplied. Then a wire from a into a parameter declared for one of
    // those types, the output designating a, and c, whose own wire to nowhere
    // shows the walk goes on.
    let sharing = |copies: [&str; 4]| {
        let mut instances: Vec<NodeInstance> = copies
            .iter()
            .map(|&node_type| instance("a", node_type, &[]))
            .collect();
        instances.push(instance("b", "sink", &[("input", "a")]));
        instances.push(instance("c", "sink", &[("input", "gone")]));
        definition(types.clone(), instances, &["a"])
    };

    // Two orders, the producers swapped between them and a different instance
    // first in each.
    for copies in [
        ["differ", "source", "sink", "not-supplied"],
        ["not-supplied", "sink", "source", "differ"],
    ] {
        assert_eq!(
            validate_wiring(&sharing(copies)),
            vec![shared("a"), unresolved("c", "input", "gone")],
            "with the instances named a in the order {copies:?}"
        );
    }
}

#[test]
fn names_of_different_kinds_pass() {
    let named_alike = definition(
        vec![
            node_type("source", &[], "note"),
            node_type("sink", &[("input", "note")], "note"),
        ],
        vec![
            // Named like its own node type.
            instance("source", "source", &[]),
            // Named like a parameter - the very one it is bound through.
            instance("input", "source", &[]),
            instance("sink", "sink", &[("input", "input")]),
            // So each node type has two instances, under different names.
            instance("other", "sink", &[("input", "source")]),
        ],
        &["sink"],
    );

    // Names shared across kinds and never within one: reported clean.
    assert_eq!(validate_wiring(&named_alike), Vec::new());
}

#[test]
fn parameter_bound_twice_is_reported() {
    let types = vec![
        node_type("source", &[], "note"),
        node_type("differ", &[], "diff"),
        node_type("sink", &[("input", "note")], "note"),
    ];
    let instances = vec![
        instance("a", "source", &[]),
        instance("z", "differ", &[]),
        // Bound to two instances that are not there.
        instance("b", "sink", &[("input", "g1"), ("input", "g2")]),
        // Bound three times, to one sound source.
        instance(
            "c",
            "sink",
            &[("input", "a"), ("input", "a"), ("input", "a")],
        ),
        // Bound to two sound sources, the second disagreeing on its type.
        instance("d", "sink", &[("input", "a"), ("input", "z")]),
        // An undeclared parameter bound twice, beside a sound binding.
        instance(
            "e",
            "sink",
            &[("stray", "a"), ("input", "a"), ("stray", "a")],
        ),
    ];

    // b, c and d each once, and e's undeclared parameter still reported.
    assert_eq!(
        validate_wiring(&definition(types, instances, &["a"])),
        vec![
            bound_twice("b", "input"),
            bound_twice("c", "input"),
            bound_twice("d", "input"),
            undeclared("e", "stray"),
            bound_twice("e", "stray"),
        ]
    );
}

#[test]
fn singly_bound_parameters_pass() {
    let fanned = definition(
        vec![
            node_type("source", &[], "note"),
            node_type("sink", &[("input", "note")], "note"),
            node_type("pair", &[("left", "note"), ("right", "note")], "note"),
        ],
        vec![
            instance("a", "source", &[]),
            // One parameter name, bound once on each of several instances.
            instance("b", "sink", &[("input", "a")]),
            instance("c", "sink", &[("input", "a")]),
            // One output bound by two parameters of one instance.
            instance("d", "pair", &[("left", "a"), ("right", "a")]),
        ],
        &["d"],
    );

    // A check counting parameter names across the definition refuses b and c,
    // and one counting sources within an instance refuses d.
    assert_eq!(validate_wiring(&fanned), Vec::new());
}

#[test]
fn name_defects_reported_together() {
    let types = vec![
        node_type("source", &[], "note"),
        node_type("lenient", &[("input", "note")], "note"),
    ];
    let instances = vec![
        // A name two instances share, first in the definition.
        instance("a", "source", &[]),
        instance("a", "source", &[]),
        instance("s", "source", &[]),
        // On one instance: a name it does not declare, bound twice.
        instance("b", "lenient", &[("hnit", "s"), ("hnit", "s")]),
    ];
    // And an output naming no instance.
    let broken = definition(types, instances, &["nowhere"]);

    // The shared name, then two defects for b, then the output.
    assert_eq!(
        validate_wiring(&broken),
        vec![
            shared("a"),
            undeclared("b", "hnit"),
            bound_twice("b", "hnit"),
            unresolved_output("nowhere"),
        ]
    );
}

/// A binding taking `input` of `source`, reported as none its node type declares.
#[cfg(test)]
fn no_such_input(instance: &str, parameter: &str, source: &str, input: &str) -> WiringDefect {
    WiringDefect::InputUnfit {
        instance: instance.to_owned(),
        parameter: parameter.to_owned(),
        source: source.to_owned(),
        input: input.to_owned(),
        fault: InputFault::NotDeclared,
    }
}

#[test]
fn routed_input_checked() {
    let types = vec![
        node_type("route", &[("draft", "note"), ("change", "diff")], "note").routing(),
        node_type("pass", &[("draft", "note")], "note"),
        node_type("take", &[("input", "note")], "note"),
        node_type("patch", &[("input", "diff")], "diff"),
    ];
    let instances = vec![
        instance("r", "route", &[])
            .branching(&[("all", &["sound", "undeclared", "crossed", "patched"])]),
        instance("p", "pass", &[]),
        // The router's declared input, into a parameter of its type: sound.
        instance("sound", "take", &[]).taking("input", "r", "draft"),
        // An input of a node that does not route and declares it: sound.
        instance("plain", "take", &[]).taking("input", "p", "draft"),
        // One such a node does not declare, and one of another type.
        instance("not_declared", "take", &[]).taking("input", "p", "brief"),
        instance("mistyped", "patch", &[]).taking("input", "p", "draft"),
        // An input the router does not declare.
        instance("undeclared", "take", &[]).taking("input", "r", "brief"),
        // The router's `diff` input into a `note` parameter.
        instance("crossed", "take", &[]).taking("input", "r", "change"),
        // The router's `diff` input into a `diff` parameter: sound.
        instance("patched", "patch", &[]).taking("input", "r", "change"),
    ];

    assert_eq!(
        validate_wiring(&definition(types, instances, &["sound"])),
        vec![
            no_such_input("not_declared", "input", "p", "brief"),
            disagreement("mistyped", "input", "diff", "note"),
            no_such_input("undeclared", "input", "r", "brief"),
            disagreement("crossed", "input", "note", "diff"),
        ]
    );
}

#[test]
fn router_gives_only_inputs() {
    let types = vec![
        node_type("source", &[], "note"),
        node_type("route", &[("draft", "note")], "note").routing(),
        node_type("take", &[("input", "note")], "note"),
    ];
    let instances = |a: NodeInstance| {
        vec![
            instance("s", "source", &[]),
            instance("r", "route", &[("draft", "s")]).branching(&[("on", &["a"])]),
            a,
        ]
    };

    // Each way of taking from a router what it does not make, every one
    // reported at once: a binding of its output, the router designated as
    // the output, and a call declared to it.
    let mut taking_all = definition(
        types.clone(),
        instances(instance("a", "take", &[("input", "r")])),
        &["r"],
    );
    taking_all.instances[0].calls = vec!["route".to_owned()];
    let defects = validate_wiring(&taking_all);
    assert_eq!(
        defects,
        vec![
            WiringDefect::RouterCalled {
                instance: "s".to_owned(),
                router: "route".to_owned(),
            },
            WiringDefect::RouterOutputTaken {
                instance: "a".to_owned(),
                parameter: "input".to_owned(),
                router: "r".to_owned(),
            },
            WiringDefect::RouterDesignated {
                definition: DEFINITION_NAME.to_owned(),
                router: "r".to_owned(),
            },
        ]
    );
    let places: Vec<(Option<&str>, Option<&str>, Option<&str>)> = defects
        .iter()
        .map(|defect| (defect.instance(), defect.parameter(), defect.call()))
        .collect();
    assert_eq!(
        places,
        [
            (Some("s"), None, Some("route")),
            (Some("a"), Some("input"), None),
            (None, None, None),
        ]
    );
    assert!(
        defects[1].to_string().contains("which makes no output"),
        "{}",
        defects[1]
    );

    // The control: the router's input taken, and another instance designated.
    let sound = definition(
        types,
        instances(instance("a", "take", &[]).taking("input", "r", "draft")),
        &["a"],
    );
    assert_eq!(validate_wiring(&sound), Vec::new());
}

#[test]
fn each_checked() {
    let types = vec![
        node_type("source", &[], "note"),
        node_type("route", &[("draft", "note")], "note").routing(),
        node_type("take", &[("input", "note")], "note"),
        node_type("pair", &[("left", "note"), ("right", "note")], "note"),
    ];
    let unfit = |instance: &str, parameter: &str| WiringDefect::EachUnfit {
        instance: instance.to_owned(),
        parameter: parameter.to_owned(),
    };

    // Each place a binding cannot be taken part by part, every one reported
    // at once and in the definition's order: two on one instance, beside a
    // router's input, beside a first context, and on a router's instance.
    let misplaced = definition(
        types.clone(),
        vec![
            instance("s", "source", &[]),
            instance("r", "route", &[("draft", "s")]).branching(&[("on", &["routed"])]),
            instance("both", "pair", &[("left", "s"), ("right", "s")])
                .each("left")
                .each("right"),
            instance("routed", "take", &[])
                .taking("input", "r", "draft")
                .each("input"),
            instance("looped", "take", &[("input", "looped")])
                .first("input", "")
                .each("input"),
            instance("router", "route", &[("draft", "s")]).each("draft"),
        ],
        &["both"],
    );
    let defects = validate_wiring(&misplaced);
    assert_eq!(
        defects,
        vec![
            WiringDefect::EachTwice {
                instance: "both".to_owned(),
                parameters: vec!["left".to_owned(), "right".to_owned()],
            },
            unfit("routed", "input"),
            unfit("looped", "input"),
            unfit("router", "draft"),
        ]
    );
    let places: Vec<(Option<&str>, Option<&str>)> = defects
        .iter()
        .map(|defect| (defect.instance(), defect.parameter()))
        .collect();
    assert_eq!(
        places,
        [
            (Some("both"), None),
            (Some("routed"), Some("input")),
            (Some("looped"), Some("input")),
            (Some("router"), Some("draft")),
        ]
    );
    assert_eq!(
        defects[0].to_string(),
        "the node 'both' takes 'left' and 'right' part by part, where at most one input of a node can be: the node runs once for each of its parts"
    );
    assert!(
        defects[1]
            .to_string()
            .starts_with("'input' of the node 'routed' is taken part by part"),
        "{}",
        defects[1]
    );

    // The control: one binding of a node's output taken part by part, beside
    // another taken whole.
    let sound = definition(
        types,
        vec![
            instance("s", "source", &[]),
            instance("one", "pair", &[("left", "s"), ("right", "s")]).each("left"),
        ],
        &["one"],
    );
    assert_eq!(validate_wiring(&sound), Vec::new());
}

#[test]
fn failed_checked() {
    let types = vec![
        node_type("source", &[], "note"),
        node_type("take", &[("input", "note")], "note"),
        node_type("pair", &[("left", "note"), ("right", "note")], "note"),
    ];
    let unfit = |instance: &str, parameter: &str| WiringDefect::FailedUnfit {
        instance: instance.to_owned(),
        parameter: parameter.to_owned(),
    };

    // Each place a failed part cannot be said, all reported in the definition's order: a binding
    // taking nothing part by part, one naming its node's own output type, and a list of an
    // instance taking failed parts taken part by part again - beside a binding taking it whole.
    let misplaced = definition(
        types.clone(),
        vec![
            instance("s", "source", &[]),
            instance("whole", "take", &[("input", "s")]).failing("input", "lost"),
            instance("same", "take", &[("input", "s")])
                .each("input")
                .failing("input", "note"),
            instance("checks", "take", &[("input", "s")])
                .each("input")
                .failing("input", "lost"),
            instance("again", "take", &[("input", "checks")]).each("input"),
            instance("read", "take", &[("input", "checks")]),
        ],
        &["read"],
    );
    let defects = validate_wiring(&misplaced);
    assert_eq!(
        defects,
        vec![
            unfit("whole", "input"),
            unfit("same", "input"),
            WiringDefect::EachOfFailed {
                instance: "again".to_owned(),
                parameter: "input".to_owned(),
                source: "checks".to_owned(),
            },
        ]
    );
    let places: Vec<(Option<&str>, Option<&str>)> = defects
        .iter()
        .map(|defect| (defect.instance(), defect.parameter()))
        .collect();
    assert_eq!(
        places,
        [
            (Some("whole"), Some("input")),
            (Some("same"), Some("input")),
            (Some("again"), Some("input")),
        ]
    );
    assert_eq!(
        defects[1].to_string(),
        "'input' of the node 'same' says what a failed part is, and only a binding taken part by part can, naming a type other than the one its node gives back, so that a failed part is told apart from the others"
    );
    assert_eq!(
        defects[2].to_string(),
        "'input' of the node 'again' takes part by part what 'checks' gives back, whose failed parts are of another type than its others, so its parts cannot be taken one at a time"
    );

    // The control: a list whose failed parts are told apart, read whole, and a list of an
    // instance that takes no failed parts taken part by part again.
    let sound = definition(
        types,
        vec![
            instance("s", "source", &[]),
            instance("checks", "pair", &[("left", "s"), ("right", "s")])
                .each("left")
                .failing("left", "lost"),
            instance("read", "take", &[("input", "checks")]),
            instance("plain", "take", &[("input", "s")]).each("input"),
            instance("again", "take", &[("input", "plain")]).each("input"),
        ],
        &["read"],
    );
    assert_eq!(validate_wiring(&sound), Vec::new());
}

#[test]
fn branches_checked() {
    let types = vec![
        node_type("source", &[], "note"),
        node_type("route", &[("draft", "note")], "note").routing(),
        node_type("take", &[("input", "note")], "note"),
    ];
    let branched = |router: &str, branches: &[(&str, &[&str])]| {
        vec![
            instance("s", "source", &[]),
            instance(router, "route", &[("draft", "s")]).branching(branches),
            instance("a", "take", &[]).taking("input", router, "draft"),
            instance("b", "take", &[]).taking("input", router, "draft"),
            instance("c", "take", &[("input", "a")]),
        ]
    };

    // Sound: every instance an edge enters in a branch, an instance in two
    // branches, and an empty branch.
    let sound = branched(
        "r",
        &[("one", &["a"]), ("both", &["a", "b"]), ("none", &[])],
    );
    assert_eq!(
        validate_wiring(&definition(types.clone(), sound, &["c"])),
        vec![]
    );

    // Each way to get it wrong, each reported once: an entered instance in no
    // branch, a branch naming an instance no edge enters (named twice,
    // reported once), the same instances named again in another order, and
    // branches on an instance whose type does not route.
    let mut broken = branched("r", &[("one", &["a", "c", "c"]), ("again", &["c", "a"])]);
    broken[4] = broken[4].clone().branching(&[("x", &["a"])]);
    assert_eq!(
        validate_wiring(&definition(types, broken, &["c"])),
        vec![
            WiringDefect::InstanceInNoBranch {
                instance: "r".to_owned(),
                entered: "b".to_owned(),
            },
            WiringDefect::BranchNamesUnentered {
                instance: "r".to_owned(),
                branch: "one".to_owned(),
                named: "c".to_owned(),
            },
            WiringDefect::BranchNamesUnentered {
                instance: "r".to_owned(),
                branch: "again".to_owned(),
                named: "c".to_owned(),
            },
            WiringDefect::RepeatedBranch {
                instance: "r".to_owned(),
                first: "one".to_owned(),
                repeated: "again".to_owned(),
            },
            WiringDefect::BranchesNotRouted {
                instance: "c".to_owned(),
            },
        ]
    );
}

#[test]
fn empty_definition_is_refused_for_its_signature() {
    let report = validate_wiring(&definition(Vec::new(), Vec::new(), &[]));

    // The count and the class: exactly one signature defect.
    assert_eq!(report, vec![signature_defect(0)]);
}

#[cfg(test)]
fn unresolved_call(instance: &str, unresolved: &str) -> WiringDefect {
    WiringDefect::UnresolvedCall {
        instance: instance.to_owned(),
        unresolved: unresolved.to_owned(),
    }
}

#[cfg(test)]
fn unportable(instance: &str, name: &str) -> WiringDefect {
    WiringDefect::UnportableCallName {
        instance: instance.to_owned(),
        name: name.to_owned(),
    }
}

#[test]
fn call_to_missing_type_is_reported() {
    let types = vec![
        node_type("source", &[], "note"),
        node_type("sink", &[("input", "note")], "note"),
    ];
    let instances = vec![
        // Two calls to node types nobody declares, beside one that resolves.
        instance("a", "source", &[]).with_calls(&["ghost", "sink", "phantom"]),
        // One more, on another instance: one defect per call, not per workflow.
        instance("b", "sink", &[("input", "a")]).with_calls(&["ghost"]),
        // An unrelated binding defect, in the same report.
        instance("c", "sink", &[("input", "nowhere")]),
        // An instance whose own node type is missing, and which calls nothing:
        // its defect is the one it always was, and nothing is added for calls.
        instance("d", "missing", &[]),
    ];
    let workflow = definition(types, instances, &["b"]);
    let report = validate_wiring(&workflow);

    assert_eq!(
        report,
        vec![
            unresolved_call("a", "ghost"),
            unresolved_call("a", "phantom"),
            unresolved_call("b", "ghost"),
            unresolved("c", "input", "nowhere"),
            WiringDefect::UnresolvedNodeType {
                instance: "d".to_owned(),
                unresolved: "missing".to_owned(),
            },
        ]
    );
    // The place is values, the call among them.
    assert_eq!(
        (
            report[1].instance(),
            report[1].parameter(),
            report[1].call()
        ),
        (Some("a"), None, Some("phantom"))
    );

    // A run of it is refused before anything is offered, carrying all five.
    match crate::Run::<std::convert::Infallible>::start(
        &workflow,
        crate::Arguments::new(),
        10,
        &mut crate::IdSource::new(),
    ) {
        Err(crate::StartRefusal::Wiring(defects)) => assert_eq!(defects, report),
        other => panic!("a workflow calling a missing node type does not start: {other:?}"),
    }
}

#[test]
fn unportable_call_name_is_reported() {
    let long_legal = "z".repeat(64);
    let too_long = "x".repeat(65);
    // Legal under Anthropic's rule alone, which allows 128.
    let anthropic_only = "y".repeat(100);
    let names: Vec<&str> = vec![
        "look up",
        "a.b",
        "\u{e9}",
        &too_long,
        &anthropic_only,
        &long_legal,
        "a-Z_9",
    ];

    let mut types: Vec<NodeType> = names
        .iter()
        .map(|&name| node_type(name, &[], "note"))
        .collect();
    types.push(node_type("source", &[], "note"));
    // A node type with an illegal name that no instance calls is never offered.
    types.push(node_type("never called", &[], "note"));

    let workflow = definition(
        types,
        vec![instance("a", "source", &[]).with_calls(&names)],
        &["a"],
    );
    let report = validate_wiring(&workflow);

    // Each declared, so only the name is wrong; searched rather than matched
    // whole, every one of them holds a legal character and would pass.
    assert_eq!(
        report,
        vec![
            unportable("a", "look up"),
            unportable("a", "a.b"),
            unportable("a", "\u{e9}"),
            unportable("a", &too_long),
            unportable("a", &anthropic_only),
        ]
    );
    assert!(matches!(
        crate::Run::<std::convert::Infallible>::start(&workflow, crate::Arguments::new(), 10, &mut crate::IdSource::new()),
        Err(crate::StartRefusal::Wiring(defects)) if defects == report
    ));
}

#[cfg(test)]
proptest! {
    /// For any name a call gives, the validator reports it exactly when it does
    /// not match `^[a-zA-Z0-9_-]{1,64}$`, the verdict coming from how the name
    /// was built, with lengths near the edges.
    #[test]
    fn call_names_match_the_rule(
        length in prop_oneof![Just(0usize), Just(1), Just(63), Just(64), Just(65), 0..130usize],
        legal in "[a-zA-Z0-9_-]{130}",
        stranger in proptest::option::of((prop_oneof![
            Just(' '), Just('.'), Just('/'), Just('\u{e9}'), Just('\u{1F600}'), Just('\n')
        ], any::<usize>())),
    ) {
        let mut name: String = legal.chars().take(length).collect();
        if let Some((stranger, at)) = stranger {
            let at = at % (name.len() + 1);
            name.insert(at, stranger);
        }
        let accepted = stranger.is_none() && (1..=64).contains(&length);

        let workflow = definition(
            vec![node_type(&name, &[], "note"), node_type("source", &[], "note")],
            vec![instance("a", "source", &[]).with_calls(&[&name])],
            &["a"],
        );
        let report = validate_wiring(&workflow);
        let reported = report
            .iter()
            .any(|defect| matches!(defect, WiringDefect::UnportableCallName { .. }));
        prop_assert_eq!(reported, !accepted, "{:?}: {:?}", name, report);
    }
}

#[cfg(test)]
#[test]
fn pass_failure_checked() {
    let types = vec![
        node_type("source", &[], "note"),
        node_type("work", &[("input", "note")], "note"),
        node_type("mend", &[("input", "lost")], "note"),
        node_type("choose", &[("input", "note")], "note").routing(),
    ];
    let unfit = |instance: &str, fault| WiringDefect::PassFailureUnfit {
        instance: instance.to_owned(),
        fault,
    };

    // Sound: a failure taken alone, of its own type, and beside the output as its own type.
    let sound = definition(
        types.clone(),
        vec![
            instance("s", "source", &[]),
            instance("w", "work", &[("input", "s")]).failed_as("lost"),
            instance("m", "mend", &[]).taking_failures("input", &[("w", true)]),
            instance("b", "work", &[]).taking_failures("input", &[("w", false), ("w", true)]),
            instance("out", "work", &[("input", "b")]),
        ],
        &["out"],
    );
    assert_eq!(validate_wiring(&sound), vec![]);

    // Every place a failure cannot be its pass's result, and every way of taking it wrongly.
    let wrong = definition(
        types,
        vec![
            instance("s", "source", &[]),
            instance("same", "work", &[("input", "s")]).failed_as("note"),
            instance("r", "choose", &[("input", "s")])
                .failed_as("lost")
                .branching(&[("on", &["taker"])]),
            instance("taker", "work", &[]).taking("input", "r", "input"),
            instance("parts", "work", &[("input", "s")])
                .each("input")
                .failed_as("lost"),
            instance("alone", "work", &[("input", "s")]).failed_as("lost"),
            instance("w", "work", &[("input", "s")]).failed_as("lost"),
            instance("plain", "work", &[]).taking_failures("input", &[("w", true)]),
            instance("none", "work", &[]).taking_failures("input", &[("s", true)]),
            instance("out", "work", &[("input", "s")]).failed_as("lost"),
        ],
        &["out"],
    );
    let defects = validate_wiring(&wrong);
    let expected = vec![
        unfit("same", PassFailureFault::LikeItsOutput),
        unfit("r", PassFailureFault::Router),
        unfit("parts", PassFailureFault::PartByPart),
        WiringDefect::PassFailureUntaken {
            instance: "alone".to_owned(),
        },
        WiringDefect::ContextTypeDisagreement {
            instance: "plain".to_owned(),
            parameter: "input".to_owned(),
            expected: crate::workflow::context_type("note"),
            produced: crate::workflow::context_type("lost"),
        },
        WiringDefect::FailureUndeclared {
            instance: "none".to_owned(),
            parameter: "input".to_owned(),
            source: "s".to_owned(),
        },
        unfit("out", PassFailureFault::Output),
    ];
    for defect in &expected {
        assert!(defects.contains(defect), "{defect:?} not in {defects:?}");
    }
    assert_eq!(defects.len(), expected.len(), "{defects:?}");

    let said: Vec<String> = defects.iter().map(ToString::to_string).collect();
    assert!(said.contains(&"the node 'same' says what its failure is with failed, and names the type it gives back, so that a failure could not be told apart from what it made".to_owned()), "{said:?}");
    assert!(said.contains(&"the node 'alone' says its failure is the result of its pass, and no binding takes it with failure = \"alone\", so a failed pass would stop there unseen".to_owned()), "{said:?}");
    assert!(said.contains(&"'input' of the node 'none' takes the failure of 's', which does not say what its failure is with failed = \"<type>\"".to_owned()), "{said:?}");
}

#[cfg(test)]
#[test]
fn pass_failure_alternatives_covered() {
    let types = vec![
        node_type("source", &[], "note"),
        node_type("work", &[("input", "note")], "note"),
        node_type("choose", &[("input", "note")], "note").routing(),
    ];
    let wired = |sources: &[(&str, bool)]| {
        definition(
            types.clone(),
            vec![
                instance("s", "source", &[]),
                instance("r", "choose", &[("input", "s")])
                    .branching(&[("a", &["y"]), ("b", &["x"])]),
                instance("y", "work", &[]).taking("input", "r", "input"),
                instance("x", "work", &[])
                    .taking("input", "r", "input")
                    .failed_as("lost"),
                instance("j", "work", &[]).taking_failures("input", sources),
            ],
            &["j"],
        )
    };

    // The failure of an instance on one of a router's branches, beside the other branch's
    // output, leaves the passes on which it made its output to no source.
    let defects = validate_wiring(&wired(&[("x", true), ("y", false)]));
    let [WiringDefect::UnsoundAlternatives(unsound)] = defects.as_slice() else {
        panic!("expected the alternatives refused, got {defects:?}");
    };
    assert_eq!(
        unsound.fault,
        crate::clock::AlternativesFault::BranchWithoutSource {
            router: "x".to_owned(),
            branch: "output".to_owned(),
        }
    );
    assert!(
        unsound.sources.contains(&(
            "the failure of 'x'".to_owned(),
            "the passes on which 'x' failed".to_owned()
        )),
        "{:?}",
        unsound.sources
    );

    // Its output and its failure both named, every pass makes one of them.
    assert_eq!(
        validate_wiring(&wired(&[("x", true), ("x", false), ("y", false)])),
        vec![]
    );
}

/// The node types the orders' tests use: a source, a step reading one note, and a router.
#[cfg(test)]
fn order_types() -> Vec<NodeType> {
    vec![
        node_type("Src", &[], "note"),
        node_type("Take", &[("input", "note")], "note"),
        node_type("Route", &[("x", "note")], "note").routing(),
    ]
}

#[cfg(test)]
#[test]
fn unresolved_order_reported() {
    // b comes after a and after a name nothing carries: the second alone is a defect.
    let workflow = definition(
        order_types(),
        vec![
            instance("a", "Src", &[]),
            instance("b", "Src", &[]).coming_after(&["a", "ghost"]),
        ],
        &["b"],
    );
    let defects = validate_wiring(&workflow);
    assert_eq!(
        defects,
        [WiringDefect::UnresolvedOrder {
            instance: "b".to_owned(),
            unresolved: "ghost".to_owned()
        }]
    );
    assert_eq!(
        defects[0].to_string(),
        "the node 'b' comes after 'ghost', which this workflow does not carry"
    );
}

#[cfg(test)]
#[test]
fn repeated_order_reported() {
    // a named three times among the instances b comes after: one defect for the name.
    let workflow = definition(
        order_types(),
        vec![
            instance("a", "Src", &[]),
            instance("b", "Src", &[]).coming_after(&["a", "a", "a"]),
        ],
        &["b"],
    );
    let defects = validate_wiring(&workflow);
    assert_eq!(
        defects,
        [WiringDefect::RepeatedOrder {
            instance: "b".to_owned(),
            repeated: "a".to_owned()
        }]
    );
    assert_eq!(
        defects[0].to_string(),
        "the node 'b' names 'a' more than once among the nodes it comes after"
    );
}

#[cfg(test)]
#[test]
fn order_cycle_reported() {
    let workflow = |instances: Vec<NodeInstance>| definition(order_types(), instances, &["a"]);

    // An instance after itself.
    let defects = validate_wiring(&workflow(vec![
        instance("a", "Src", &[]).coming_after(&["a"]),
    ]));
    assert_eq!(
        defects,
        [WiringDefect::OrderedAfterItself {
            instance: "a".to_owned()
        }]
    );
    assert_eq!(
        defects[0].to_string(),
        "the node 'a' comes after itself, so it can never run"
    );

    // Two instances each after the other, and an order closing a cycle through a binding that
    // declares no first context: neither can start.
    let cycle = |instances: &[&str]| {
        vec![WiringDefect::CycleUnstarted {
            instances: instances.iter().map(|&name| name.to_owned()).collect(),
        }]
    };
    assert_eq!(
        validate_wiring(&workflow(vec![
            instance("a", "Src", &[]).coming_after(&["b"]),
            instance("b", "Src", &[]).coming_after(&["a"]),
        ])),
        cycle(&["a", "b"])
    );
    assert_eq!(
        validate_wiring(&workflow(vec![
            instance("a", "Take", &[("input", "x")]),
            instance("x", "Src", &[]).coming_after(&["a"]),
        ])),
        cycle(&["a", "x"])
    );
    // An order on a router whose input the instance takes with a first context: the order has
    // none, so the cycle through the router cannot start either.
    assert_eq!(
        validate_wiring(&definition(
            order_types(),
            vec![
                instance("a", "Take", &[])
                    .taking("input", "r", "x")
                    .first("input", "")
                    .coming_after(&["r"]),
                instance("r", "Route", &[("x", "a")])
                    .branching(&[("again", &["a"]), ("done", &["out"])]),
                instance("out", "Take", &[]).taking("input", "r", "x"),
            ],
            &["out"],
        )),
        cycle(&["a", "r"])
    );

    // The control: the binding back declaring a first context starts the cycle, the order on it
    // kept on the cycle's passes.
    let started = workflow(vec![
        instance("a", "Take", &[("input", "x")]).first("input", ""),
        instance("x", "Src", &[]).coming_after(&["a"]),
    ]);
    assert_eq!(validate_wiring(&started), vec![]);
    let clocks = Clocks::new(&started);
    let through_a = crate::clock::Clock::Cycle("a".to_owned());
    assert_eq!((clocks.of("a"), clocks.of("x")), (&through_a, &through_a));
}

#[cfg(test)]
#[test]
fn unpaired_orders_reported() {
    // y and z are on two branches of one router: j, after both, and k, reading y and after z,
    // have no pass to run on.
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Take", &[("input", "note")], "note"),
        node_type("Draft", &[("brief", "note"), ("feedback", "note")], "note"),
        node_type("Route", &[("draft", "note")], "note").routing(),
    ];
    let workflow = definition(
        types,
        vec![
            instance("b", "Src", &[]),
            instance("d", "Draft", &[("brief", "b")])
                .taking("feedback", "r", "draft")
                .first("feedback", ""),
            instance("r", "Route", &[("draft", "d")]).branching(&[
                ("back", &["d"]),
                ("ya", &["d", "y"]),
                ("za", &["d", "z"]),
            ]),
            instance("y", "Take", &[]).taking("input", "r", "draft"),
            instance("z", "Take", &[]).taking("input", "r", "draft"),
            instance("j", "Src", &[]).coming_after(&["y", "z"]),
            instance("k", "Take", &[("input", "y")]).coming_after(&["z"]),
        ],
        &["b"],
    );
    let on = |branch: &str| format!("the passes on which 'r' takes '{branch}'");
    let defects = validate_wiring(&workflow);
    assert_eq!(
        defects,
        [
            WiringDefect::Unpaired(crate::Unpaired {
                instance: "j".to_owned(),
                inputs: vec![],
                orders: vec![("y".to_owned(), on("ya")), ("z".to_owned(), on("za"))],
            }),
            WiringDefect::Unpaired(crate::Unpaired {
                instance: "k".to_owned(),
                inputs: vec![("input".to_owned(), on("ya"))],
                orders: vec![("z".to_owned(), on("za"))],
            }),
        ]
    );
    assert_eq!(
        defects[1].to_string(),
        "the inputs and orders of 'k' come on passes no one of which encloses the others, so no activation of it could be given one pass's contexts: 'input' on the passes on which 'r' takes 'ya', after 'z' on the passes on which 'r' takes 'za'"
    );
    assert!(
        defects[0]
            .to_string()
            .starts_with("the orders of 'j' come on passes no one of which encloses the others"),
        "{}",
        defects[0]
    );
}

#[cfg(test)]
#[test]
fn orders_enter_a_routers_branches() {
    // y comes after the router r: r's branch naming y is sound, a router naming no branch for it
    // has an edge into y none of its branches names, and one naming y beside n, which reads r,
    // sound again.
    let workflow = |branches: &[(&str, &[&str])]| {
        definition(
            order_types(),
            vec![
                instance("s", "Src", &[]),
                instance("r", "Route", &[("x", "s")]).branching(branches),
                instance("y", "Src", &[]).coming_after(&["r"]),
                instance("n", "Take", &[]).taking("input", "r", "x"),
            ],
            &["s"],
        )
    };
    assert_eq!(
        validate_wiring(&workflow(&[("go", &["y"]), ("stop", &["n"])])),
        vec![]
    );
    assert_eq!(
        validate_wiring(&workflow(&[("stop", &["n"])])),
        [WiringDefect::InstanceInNoBranch {
            instance: "r".to_owned(),
            entered: "y".to_owned()
        }]
    );
    assert_eq!(validate_wiring(&workflow(&[("both", &["y", "n"])])), vec![]);
}

#[cfg(test)]
#[test]
fn rounds_off_a_cycle_reported() {
    // `look` takes `candidates`' list in rounds; `candidates` reads back `back`, of `look` or of a
    // router going round, with its first context declared or not.
    let types = vec![
        node_type("Src", &[], "note"),
        node_type(
            "Candidates",
            &[("brief", "note"), ("more", "found")],
            "item",
        ),
        node_type("Look", &[("item", "item")], "found"),
        node_type("Route", &[("x", "found")], "note").routing(),
    ];
    let shape = |back: Option<NodeInstance>, router: bool| {
        let mut look = instance("look", "Look", &[("item", "candidates")]).each("item");
        look.bindings[0].rounds = Some(3);
        let mut instances = vec![instance("seed", "Src", &[]), look];
        instances.extend(back);
        if router {
            instances.push(
                instance("again", "Route", &[("x", "look")])
                    .branching(&[("round", &["candidates"])]),
            );
        }
        definition(types.clone(), instances, &["look"])
    };
    let rounds_off = vec![WiringDefect::RoundsOffACycle {
        instance: "look".to_owned(),
        parameter: "item".to_owned(),
    }];

    // The measured shape is sound.
    let back = instance(
        "candidates",
        "Candidates",
        &[("brief", "seed"), ("more", "look")],
    )
    .first("more", "");
    assert_eq!(validate_wiring(&shape(Some(back), false)), vec![]);

    // No way back: the list step reads its brief alone, its `more` given as an argument.
    let alone = instance("candidates", "Candidates", &[("brief", "seed")]);
    let defects = validate_wiring(&shape(Some(alone), false));
    assert_eq!(defects, rounds_off);
    assert_eq!(
        defects[0].to_string(),
        "'item' of the node 'look' takes its list in rounds, which go round a cycle through the node and the list's source that a first context starts and no router is on, and there is no such cycle"
    );

    // The way back through a router: a loop of its own, not rounds.
    let routed = instance("candidates", "Candidates", &[("brief", "seed")])
        .taking("more", "again", "x")
        .first("more", "");
    assert_eq!(validate_wiring(&shape(Some(routed), true)), rounds_off);

    // A way back no first context starts is the cycle defect, and rounds are not asked of it.
    let unstarted = instance(
        "candidates",
        "Candidates",
        &[("brief", "seed"), ("more", "look")],
    );
    assert!(matches!(
        validate_wiring(&shape(Some(unstarted), false)).as_slice(),
        [WiringDefect::CycleUnstarted { .. }]
    ));
}

#[cfg(test)]
#[test]
fn rounds_twice_on_a_cycle_reported() {
    // `candidates` lists, `look` takes that list in rounds, `sift` takes what `look` gives back
    // in rounds too or whole, and `candidates` reads `sift` back.
    let types = vec![
        node_type("Src", &[], "note"),
        node_type(
            "Candidates",
            &[("brief", "note"), ("more", "found")],
            "item",
        ),
        node_type("Look", &[("item", "item")], "found"),
        node_type("Sift", &[("found", "found")], "found"),
    ];
    let shape = |sifted: Option<u64>| {
        let mut look = instance("look", "Look", &[("item", "candidates")]).each("item");
        look.bindings[0].rounds = Some(3);
        let mut sift = instance("sift", "Sift", &[("found", "look")]);
        if let Some(cap) = sifted {
            sift = sift.each("found");
            sift.bindings[0].rounds = Some(cap);
        }
        let candidates = instance(
            "candidates",
            "Candidates",
            &[("brief", "seed"), ("more", "sift")],
        )
        .first("more", "");
        definition(
            types.clone(),
            vec![instance("seed", "Src", &[]), candidates, look, sift],
            &["sift"],
        )
    };

    // One defect naming both, in the definition's order, as a person reads it.
    let defects = validate_wiring(&shape(Some(2)));
    assert_eq!(
        defects,
        [WiringDefect::RoundsTwiceOnACycle {
            bindings: vec![
                ("look".to_owned(), "item".to_owned()),
                ("sift".to_owned(), "found".to_owned()),
            ],
        }]
    );
    assert_eq!(
        defects[0].to_string(),
        "'item' of the node 'look' and 'found' of the node 'sift' take their lists in rounds on one cycle, which goes round in the rounds of one binding alone"
    );
    assert_eq!(defects[0].instance(), Some("look"));
    assert_eq!(defects[0].parameter(), None);

    // The control: the second list taken whole.
    assert_eq!(validate_wiring(&shape(None)), vec![]);
}

#[cfg(test)]
#[test]
fn endings_checked() {
    // `gate` routes `seed` to `done` or `early`; `marked` declares its failure.
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Take", &[("input", "note")], "note"),
        node_type("Route", &[("input", "note")], "note").routing(),
    ];
    let shape = |endings: &[(&str, &str)]| {
        let workflow = definition(
            types.clone(),
            vec![
                instance("seed", "Src", &[]),
                instance("gate", "Route", &[("input", "seed")])
                    .branching(&[("go", &["done"]), ("stop", &["early"])]),
                instance("done", "Take", &[]).taking("input", "gate", "input"),
                instance("early", "Take", &[]).taking("input", "gate", "input"),
            ],
            &[],
        );
        ending_at(workflow, endings)
    };
    let named = |defect: &WiringDefect| defect.to_string();

    // Sound: two endings, no output; and the control, one output and no endings.
    assert_eq!(
        validate_wiring(&shape(&[("done", "done"), ("early", "early")])),
        vec![]
    );
    let mut one = shape(&[]);
    one.designated_outputs = vec!["done".to_owned()];
    assert_eq!(validate_wiring(&one), vec![]);

    // Neither an output nor endings.
    let defects = validate_wiring(&shape(&[]));
    assert_eq!(
        defects.iter().map(named).collect::<Vec<_>>(),
        [
            "the workflow 'workflow' designates no output and names no endings, where it needs one output or its endings"
        ]
    );

    // An output beside endings; an ending naming nothing, a router, and two on one instance,
    // all at once and in the order named.
    let mut beside = shape(&[("done", "done")]);
    beside.designated_outputs = vec!["done".to_owned()];
    assert_eq!(
        validate_wiring(&beside),
        [WiringDefect::EndingsBesideOutput {
            definition: DEFINITION_NAME.to_owned()
        }]
    );
    let defects = validate_wiring(&shape(&[
        ("lost", "nowhere"),
        ("routed", "gate"),
        ("done", "done"),
        ("finished", "done"),
    ]));
    assert_eq!(
        defects,
        [
            WiringDefect::UnresolvedEnding {
                definition: DEFINITION_NAME.to_owned(),
                ending: "lost".to_owned(),
                unresolved: "nowhere".to_owned(),
            },
            WiringDefect::RouterEnding {
                definition: DEFINITION_NAME.to_owned(),
                ending: "routed".to_owned(),
                router: "gate".to_owned(),
            },
            WiringDefect::EndingsOnOneInstance {
                instance: "done".to_owned(),
                endings: vec!["done".to_owned(), "finished".to_owned()],
            },
        ]
    );
    assert_eq!(
        defects.iter().map(named).collect::<Vec<_>>(),
        [
            "the workflow 'workflow' ends at 'lost' with the output of 'nowhere', which this workflow does not carry",
            "the workflow 'workflow' ends at 'routed' with the router 'gate', which makes no output and ends in no named way; name the branch it ends on and the input it ends with",
            "the endings 'done' and 'finished' all end with the output of the node 'done', so a run reaching it could not tell which",
        ]
    );
    assert_eq!(
        named(&WiringDefect::EndingsBesideOutput {
            definition: DEFINITION_NAME.to_owned()
        }),
        "the workflow 'workflow' designates an output beside the endings it names in its place"
    );

    // A failure declared on an ending's instance is refused as on the output's.
    let mut failing = shape(&[("done", "done"), ("early", "early")]);
    failing.instances[2] = failing.instances[2].clone().failed_as("lost");
    assert!(
        validate_wiring(&failing).iter().any(|defect| matches!(
            defect,
            WiringDefect::PassFailureUnfit {
                fault: PassFailureFault::Output,
                ..
            }
        )),
        "{:?}",
        validate_wiring(&failing)
    );
}

#[cfg(test)]
#[test]
fn node_endings_checked() {
    // `check` ends at `pass` or `fail`; `ok` takes `pass`, and `fail` is passed on as the
    // workflow's `broken`.
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Check", &[("input", "note")], "note").ending_in(&["pass", "fail"]),
        node_type("Take", &[("input", "note")], "note"),
    ];
    let shape = |ok: NodeInstance, passed: Option<&str>| {
        let workflow = definition(
            types.clone(),
            vec![
                instance("seed", "Src", &[]),
                instance("check", "Check", &[("input", "seed")]),
                ok,
            ],
            &[],
        );
        let mut workflow = ending_at(workflow, &[("fine", "ok"), ("broken", "check")]);
        workflow.endings[1].ending = passed.map(str::to_owned);
        workflow
    };
    let ok = || instance("ok", "Take", &[]).at_ending("input", "check", "pass");
    let named =
        |defects: &[WiringDefect]| defects.iter().map(ToString::to_string).collect::<Vec<_>>();

    // Sound.
    assert_eq!(validate_wiring(&shape(ok(), Some("fail"))), vec![]);

    // A binding by name, and one naming an ending not declared: each one defect; `pass` then
    // taken by nothing.
    let by_name = validate_wiring(&shape(
        instance("ok", "Take", &[("input", "check")]),
        Some("fail"),
    ));
    assert_eq!(
        named(&by_name),
        [
            "'input' of the node 'ok' takes the output of 'check', which ends in several ways, without naming the one it takes",
            "the node 'check' can end at 'pass', and nothing takes what it makes there nor ends the workflow there",
        ]
    );
    let undeclared = validate_wiring(&shape(
        instance("ok", "Take", &[]).at_ending("input", "check", "maybe"),
        Some("fail"),
    ));
    assert_eq!(
        undeclared[0],
        WiringDefect::EndingUnfit {
            instance: "ok".to_owned(),
            parameter: "input".to_owned(),
            source: "check".to_owned(),
            named: Some("maybe".to_owned()),
        }
    );
    assert_eq!(
        undeclared[0].to_string(),
        "'input' of the node 'ok' reads 'check' where it ends at 'maybe', an ending its node type does not declare"
    );

    // The workflow's ending passing on none, or one not declared; `fail` then taken by nothing.
    for (passed, said) in [
        (
            None,
            "the workflow 'workflow' ends at 'broken' with the output of 'check', which ends in several ways, without naming the one it passes on",
        ),
        (
            Some("maybe"),
            "the workflow 'workflow' ends at 'broken' when 'check' ends at 'maybe', which its node type does not declare",
        ),
    ] {
        let defects = validate_wiring(&shape(ok(), passed));
        assert_eq!(
            named(&defects),
            [
                said,
                "the node 'check' can end at 'fail', and nothing takes what it makes there nor ends the workflow there",
            ]
        );
    }

    // An ending taken where its node type declares none.
    let mut none = shape(ok(), Some("fail"));
    none.node_types[1].endings.clear();
    assert!(
        validate_wiring(&none)
            .iter()
            .any(|defect| matches!(defect, WiringDefect::EndingUnfit { named: Some(_), .. })),
        "{:?}",
        validate_wiring(&none)
    );

    // A failure declared on an instance whose node type declares endings.
    let mut failing = shape(ok(), Some("fail"));
    failing.instances[1] = failing.instances[1].clone().failed_as("lost");
    assert!(
        validate_wiring(&failing).iter().any(|defect| matches!(
            defect,
            WiringDefect::PassFailureUnfit {
                fault: PassFailureFault::Endings,
                ..
            }
        )),
        "{:?}",
        validate_wiring(&failing)
    );

    // Two endings of the workflow passing on two endings of one instance: sound; on one ending
    // of it, the endings on one instance.
    let passed = |first: &str, second: &str| {
        let workflow = definition(
            types.clone(),
            vec![
                instance("seed", "Src", &[]),
                instance("check", "Check", &[("input", "seed")]),
            ],
            &[],
        );
        let mut workflow = ending_at(workflow, &[("ok", "check"), ("bad", "check")]);
        workflow.endings[0].ending = Some(first.to_owned());
        workflow.endings[1].ending = Some(second.to_owned());
        workflow
    };
    assert_eq!(validate_wiring(&passed("pass", "fail")), vec![]);
    assert_eq!(
        named(&validate_wiring(&passed("fail", "fail"))),
        [
            "the endings 'ok' and 'bad' all end with the output of the node 'check', so a run reaching it could not tell which",
            "the node 'check' can end at 'pass', and nothing takes what it makes there nor ends the workflow there",
        ]
    );

    // Designated the output, an instance with endings is one defect, its endings not untaken.
    let output = definition(
        types.clone(),
        vec![
            instance("seed", "Src", &[]),
            instance("check", "Check", &[("input", "seed")]),
        ],
        &["check"],
    );
    assert_eq!(
        named(&validate_wiring(&output)),
        [
            "the workflow 'workflow' designates 'check' its output, which ends in several ways; name the workflow's endings in place of its output"
        ]
    );

    // An ending named of a router: the router's one defect, no other.
    let mut types = types.clone();
    types.push(node_type("Route", &[("x", "note")], "note").routing());
    let router = definition(
        types.clone(),
        vec![
            instance("seed", "Src", &[]),
            instance("r", "Route", &[("x", "seed")]).branching(&[("go", &["t"])]),
            instance("t", "Take", &[]).at_ending("input", "r", "pass"),
        ],
        &["t"],
    );
    let defects = validate_wiring(&router);
    assert_eq!(defects.len(), 1, "{defects:?}");
    assert!(
        matches!(defects[0], WiringDefect::RouterOutputTaken { .. }),
        "{defects:?}"
    );

    // Alternatives beneath a router, one an ending of a step on its branch: the ending they
    // leave uncovered named.
    let mut nested = definition(
        types,
        vec![
            instance("seed", "Src", &[]),
            instance("r", "Route", &[("x", "seed")]).branching(&[("go", &["x"]), ("no", &["y"])]),
            instance("x", "Check", &[]).taking("input", "r", "x"),
            instance("y", "Take", &[]).taking("input", "r", "x"),
            instance("v", "Take", &[]).at_ending("input", "x", "fail"),
            instance("w", "Take", &[]).at_ending("input", "x", "pass"),
        ],
        &["w"],
    );
    nested.instances[5].bindings[0]
        .alternatives
        .push(crate::workflow::Source {
            instance: "y".to_owned(),
            input: None,
            failure: false,
            ending: None,
        });
    assert_eq!(
        named(&validate_wiring(&nested)),
        [
            "'input' of the node 'w' is given whichever of its sources was made on a pass, and the branch 'fail' of the router 'x' makes none of them: the ending 'pass' of 'x' on the passes on which 'x' ended at 'pass', 'y' on the passes on which 'r' takes 'no'"
        ]
    );
}

/// What a person reads of each defect of `workflow`.
#[cfg(test)]
fn told(workflow: &WorkflowDefinition) -> Vec<String> {
    validate_wiring(workflow)
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn inputs_named_once_checked() {
    // The type `t`, of a parameter `plan` and `globals`, used by no instance.
    let shape = |globals: &[&str]| {
        definition(
            vec![
                node_type("source", &[], "note"),
                node_type("t", &[("plan", "note")], "note").with_globals(globals),
            ],
            vec![instance("a", "source", &[])],
            &["a"],
        )
    };
    let twice = |global: &str| WiringDefect::InputNamedTwice {
        node_type: "t".to_owned(),
        global: context_type(global),
    };

    // A global of a parameter's type is told apart by its name.
    assert_eq!(validate_wiring(&shape(&["note", "policy"])), vec![]);

    // One of a parameter's name, and one listed three times, each once, the instance fields empty.
    let defects = validate_wiring(&shape(&["policy", "plan", "policy", "policy"]));
    assert_eq!(defects, [twice("policy"), twice("plan")]);
    assert_eq!(
        defects[1].to_string(),
        "the node type 't' reads the global 'plan' beside another input named 'plan', and a node is given each under its name"
    );
    assert_eq!(
        (defects[1].instance(), defects[1].parameter()),
        (None, None)
    );
}

#[test]
fn globals_checked() {
    // `read` makes a `policy`, `use` reads it or its model calls what does, `gate` routes.
    let types = vec![
        node_type("Read", &[], "policy"),
        node_type("Plain", &[], "note"),
        node_type("Use", &[], "note").with_globals(&["policy"]),
        node_type("Fork", &[], "policy").ending_in(&["pass", "fail"]),
        node_type("Take", &[("input", "policy")], "note"),
        node_type("Mend", &[("input", "lost")], "note"),
        node_type("Gate", &[("input", "policy")], "note").routing(),
    ];
    let shape = |last: NodeInstance, globals: &[(&str, &str)]| {
        let workflow = definition(
            types.clone(),
            vec![
                last,
                instance("read", "Read", &[]),
                instance("plain", "Plain", &[]),
                instance("fork", "Fork", &[]),
                instance("pass", "Take", &[]).at_ending("input", "fork", "pass"),
                instance("fail", "Take", &[]).at_ending("input", "fork", "fail"),
                instance("may", "Read", &[]).failed_as("lost"),
                instance("mend", "Mend", &[]).taking_failures("input", &[("may", true)]),
                instance("gate", "Gate", &[("input", "read")]).branching(&[("go", &["next"])]),
                instance("next", "Take", &[]).taking("input", "gate", "input"),
            ],
            &["last"],
        );
        supplying(workflow, globals)
    };
    let reading = || instance("last", "Use", &[]);

    // Sound: read by a node of the workflow, or through what its model may call, and supplied or
    // left to the run's arguments.
    let calling = || instance("last", "Plain", &[]).with_calls(&["Use"]);
    for last in [reading(), calling()] {
        for globals in [&[("policy", "read")][..], &[]] {
            assert_eq!(told(&shape(last.clone(), globals)), [""; 0]);
        }
    }

    // Each entry that cannot supply its global, told as a sentence.
    for (supplier, expected) in [
        (
            "nowhere",
            "the workflow 'workflow' takes the global 'policy' from 'nowhere', which this workflow does not carry",
        ),
        (
            "plain",
            "the node 'plain' supplies the global 'policy', and its type produces 'note'",
        ),
        (
            "gate",
            "the node 'gate' supplies the global 'policy', and it is a router, which makes no output",
        ),
        (
            "may",
            "the node 'may' supplies the global 'policy', and says with failed what its failure is, so that a run could go on without the global",
        ),
        (
            "fork",
            "the node 'fork' supplies the global 'policy', and it ends in several ways, where nothing reading a global says which it takes",
        ),
    ] {
        assert_eq!(
            told(&shape(reading(), &[("policy", supplier)])),
            [expected],
            "{supplier}"
        );
    }

    // A router reading a global hands on its parameters and no global.
    let mut handed = shape(reading(), &[]);
    handed.node_types[6] = handed.node_types[6].clone().with_globals(&["policy"]);
    assert_eq!(told(&handed), [""; 0]);
    let next = handed.instances.last_mut().expect("next");
    *next = instance("next", "Take", &[]).taking("input", "gate", "policy");
    assert_eq!(
        told(&handed),
        [
            "'input' of the node 'next' takes the input 'policy' of 'gate', which is no parameter its node type declares"
        ]
    );

    // Read by nothing, and reported beside its other fault.
    let plain = || instance("last", "Plain", &[]);
    assert_eq!(
        told(&shape(plain(), &[("policy", "read"), ("brief", "nowhere")])),
        [
            "the workflow 'workflow' takes the global 'policy' from the node 'read', and no node of it reads that global",
            "the workflow 'workflow' takes the global 'brief' from 'nowhere', which this workflow does not carry",
            "the workflow 'workflow' takes the global 'brief' from the node 'nowhere', and no node of it reads that global",
        ]
    );

    // Supplied three times over, once, whichever instance.
    assert_eq!(
        told(&shape(
            reading(),
            &[("policy", "read"), ("policy", "read"), ("policy", "read")]
        )),
        [
            "the workflow 'workflow' takes the global 'policy' from more than one node, and a run has one context of it"
        ]
    );

    // A supplier sharing its name with another instance is not compared.
    let mut shared = shape(reading(), &[("policy", "read")]);
    shared.instances.insert(0, instance("read", "Plain", &[]));
    assert_eq!(
        validate_wiring(&shared),
        [WiringDefect::RepeatedInstance {
            instance: "read".to_owned()
        }]
    );
}

#[test]
fn suppliers_made_once_checked() {
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Step", &[("input", "note")], "note"),
        node_type("Two", &[("input", "note"), ("more", "note")], "note"),
        node_type("Mend", &[("input", "lost")], "note"),
        node_type("Route", &[("input", "note")], "note").routing(),
        node_type("Use", &[], "note").with_globals(&["note"]),
    ];
    // `candidates` lists, `look` takes that list in rounds, and `after` reads it once they end.
    let mut look = instance("look", "Step", &[("input", "candidates")]).each("input");
    look.bindings[0].rounds = Some(3);
    let workflow = definition(
        types,
        vec![
            instance("last", "Use", &[]),
            instance("seed", "Src", &[]),
            instance("parts", "Step", &[("input", "seed")]).each("input"),
            instance("candidates", "Two", &[("input", "seed"), ("more", "look")]).first("more", ""),
            look,
            instance("after", "Step", &[("input", "look")]),
            instance("gate", "Route", &[("input", "body")])
                .branching(&[("again", &["body"]), ("on", &["out"])]),
            instance("body", "Step", &[])
                .taking("input", "gate", "input")
                .first("input", ""),
            instance("out", "Step", &[]).taking("input", "gate", "input"),
            instance("may", "Step", &[("input", "seed")]).failed_as("lost"),
            instance("made", "Step", &[("input", "may")]),
            instance("mend", "Mend", &[]).taking_failures("input", &[("may", true)]),
        ],
        &["last"],
    );
    let from = |supplier: &str| told(&supplying(workflow.clone(), &[("note", supplier)]));

    // On the run's one pass: with no input, taken part by part, and reading what rounds left.
    for once in ["seed", "parts", "after"] {
        assert_eq!(from(once), [""; 0], "{once}");
    }

    // On any other: a loop's, a branch's, behind a step that may fail, and in rounds.
    for (supplier, passes) in [
        (
            "body",
            "a first context declared, then the passes on which 'gate' takes 'again'",
        ),
        ("out", "the passes on which 'gate' takes 'on'"),
        ("made", "the passes on which 'may' made its output"),
        ("mend", "the passes on which 'may' failed"),
        ("look", "the passes of the cycle through 'candidates'"),
        ("candidates", "the passes of the cycle through 'candidates'"),
    ] {
        assert_eq!(
            from(supplier),
            [format!(
                "the node '{supplier}' supplies the global 'note', which a run has one context of, and runs on {passes}, where only a node on the run's one pass runs exactly once"
            )],
            "{supplier}"
        );
    }
    let defects = validate_wiring(&supplying(workflow.clone(), &[("note", "body")]));
    assert_eq!(
        (defects[0].instance(), defects[0].parameter()),
        (Some("body"), None)
    );
}

#[test]
fn supplier_waiting_on_a_reader_reported() {
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Step", &[("input", "note")], "note"),
        node_type("Two", &[("input", "note"), ("more", "note")], "note"),
        node_type("Use", &[], "note").with_globals(&["note"]),
        node_type("Turn", &[("input", "note")], "note").with_globals(&["note"]),
        node_type("Other", &[], "note").with_globals(&["rules"]),
        node_type("Rules", &[("input", "note")], "rules"),
    ];
    // `supply` as given, waiting on what `more` holds; `last` reads the global too.
    let shape = |supply: NodeInstance, more: Vec<NodeInstance>| {
        let mut instances = vec![
            instance("last", "Use", &[]),
            supply,
            instance("seed", "Src", &[]),
        ];
        instances.extend(more);
        supplying(
            definition(types.clone(), instances, &["last"]),
            &[("note", "supply")],
        )
    };
    let step = |source: &str| instance("supply", "Step", &[("input", source)]);
    let waits = |reader: &str| {
        [format!(
            "the node 'supply' supplies the global 'note' and can run only after '{reader}', which reads it, so neither can ever run"
        )]
    };

    // The control: a supplier waiting on what reads nothing.
    assert_eq!(told(&shape(step("seed"), vec![])), [""; 0]);

    // Itself, by its own type or by what its model may call.
    for own in [
        instance("supply", "Use", &[]),
        instance("supply", "Src", &[]).with_calls(&["Use"]),
    ] {
        assert_eq!(
            told(&shape(own, vec![])),
            ["the node 'supply' supplies the global 'note' and reads it, so it can never run"]
        );
    }

    // Through a binding, two of them, an order, and a reader's call.
    let reader = || instance("reader", "Use", &[]);
    assert_eq!(
        told(&shape(step("reader"), vec![reader()])),
        waits("reader")
    );
    let between = instance("between", "Step", &[("input", "reader")]);
    assert_eq!(
        told(&shape(step("between"), vec![between, reader()])),
        waits("reader")
    );
    assert_eq!(
        told(&shape(
            step("seed").coming_after(&["reader"]),
            vec![reader()]
        )),
        waits("reader")
    );
    let calling = instance("reader", "Src", &[]).with_calls(&["Use"]);
    assert_eq!(told(&shape(step("reader"), vec![calling])), waits("reader"));

    // Through a list taken in rounds, one of whose steps reads the global.
    let mut look = instance("look", "Step", &[("input", "candidates")]).each("input");
    look.bindings[0].rounds = Some(3);
    let candidates =
        instance("candidates", "Two", &[("input", "seed"), ("more", "sift")]).first("more", "");
    let sift = instance("sift", "Turn", &[("input", "look")]);
    assert_eq!(
        told(&shape(step("look"), vec![look, candidates, sift])),
        waits("sift")
    );

    // Through another global, whose supplier reads this one: each of the two waits on the other.
    let mut two = shape(
        instance("supply", "Other", &[]),
        vec![
            instance("reader", "Turn", &[("input", "seed")]),
            instance("rules", "Rules", &[("input", "reader")]),
        ],
    );
    two.globals.push(GlobalSource {
        context_type: context_type("rules"),
        instance: "rules".to_owned(),
    });
    assert_eq!(
        told(&two),
        [
            &waits("reader")[0],
            "the node 'rules' supplies the global 'rules' and can run only after 'supply', which reads it, so neither can ever run"
        ]
    );
}

#[cfg(test)]
#[test]
fn order_endings_checked() {
    // `judge` ends at `none`, which only an order takes, or at `failed`, which `fix` reads.
    let types = vec![
        node_type("Judge", &[], "note").ending_in(&["none", "failed"]),
        node_type("Src", &[], "note"),
        node_type("Take", &[("input", "note")], "note"),
        node_type("Route", &[("x", "note")], "note").routing(),
    ];
    let shape = |next: NodeInstance| {
        ending_at(
            definition(
                types.clone(),
                vec![
                    instance("judge", "Judge", &[]),
                    next,
                    instance("fix", "Take", &[]).at_ending("input", "judge", "failed"),
                ],
                &[],
            ),
            &[("next", "next"), ("fix", "fix")],
        )
    };
    let next = || instance("next", "Src", &[]);
    let named =
        |defects: &[WiringDefect]| defects.iter().map(ToString::to_string).collect::<Vec<_>>();
    assert_eq!(
        validate_wiring(&shape(next().after_ending("judge", "none"))),
        vec![]
    );

    // Named alone the order is kept at every ending and takes none of them.
    let untaken = "the node 'judge' can end at 'none', and nothing takes what it makes there nor ends the workflow there";
    assert_eq!(
        named(&validate_wiring(&shape(next().coming_after(&["judge"])))),
        [untaken]
    );

    // An ending its node type does not declare; one of a node declaring none, and of a router,
    // whose branches are no endings; and one of an instance that is not there, named once.
    let unfit = "the node 'next' comes after 'judge' ending at 'maybe', which its node type does not declare";
    assert_eq!(
        named(&validate_wiring(&shape(
            next().after_ending("judge", "maybe")
        ))),
        [unfit, untaken]
    );
    let mut plain = shape(next().after_ending("judge", "none"));
    plain
        .instances
        .push(instance("last", "Src", &[]).after_ending("fix", "none"));
    assert_eq!(
        named(&validate_wiring(&plain)),
        [
            "the node 'last' comes after 'fix' ending at 'none', which its node type does not declare"
        ]
    );
    let mut routed = shape(next().after_ending("judge", "none"));
    routed
        .instances
        .push(instance("r", "Route", &[("x", "fix")]).branching(&[("none", &["last"])]));
    routed
        .instances
        .push(instance("last", "Src", &[]).after_ending("r", "none"));
    assert_eq!(
        named(&validate_wiring(&routed)),
        ["the node 'last' comes after 'r' ending at 'none', which its node type does not declare"]
    );
    assert_eq!(
        named(&validate_wiring(&shape(
            next().after_ending("ghost", "none")
        ))),
        [
            "the node 'next' comes after 'ghost', which this workflow does not carry",
            untaken
        ]
    );

    // Two orders after one instance are one named twice, whatever their endings.
    let twice = next()
        .after_ending("judge", "none")
        .after_ending("judge", "failed");
    assert_eq!(
        named(&validate_wiring(&shape(twice))),
        ["the node 'next' names 'judge' more than once among the nodes it comes after"]
    );

    // An order after one ending beside a binding of the other share no pass.
    let mut both = shape(next().after_ending("judge", "none"));
    both.instances[2] = both.instances[2].clone().after_ending("judge", "none");
    assert_eq!(
        named(&validate_wiring(&both)),
        [
            "the inputs and orders of 'fix' come on passes no one of which encloses the others, so no activation of it could be given one pass's contexts: 'input' on the passes on which 'judge' ended at 'failed', after 'judge' on the passes on which 'judge' ended at 'none'"
        ]
    );
}

#[cfg(test)]
#[test]
fn ending_branches_checked() {
    use crate::workflow::ending_on;
    // `ask` stops, skips or goes on to `go`; the workflow ends on `stop` and with `go`.
    let types = vec![
        node_type("Src", &[], "note"),
        node_type("Ask", &[("q", "note")], "note").routing(),
        node_type("Take", &[("input", "note")], "note"),
    ];
    let shape = |branches: &[(&str, &[&str])]| {
        let workflow = definition(
            types.clone(),
            vec![
                instance("seed", "Src", &[]),
                instance("ask", "Ask", &[("q", "seed")]).branching(branches),
                instance("go", "Take", &[]).taking("input", "ask", "q"),
            ],
            &[],
        );
        ending_at(workflow, &[("went", "go")])
    };
    let asked: &[(&str, &[&str])] = &[("stop", &[]), ("skip", &[]), ("on", &["go"])];
    let said = |workflow: &WorkflowDefinition| -> Vec<String> {
        validate_wiring(workflow)
            .iter()
            .map(ToString::to_string)
            .collect()
    };

    // Sound with one ended on beside another naming none, and with both; with neither the two
    // name the same instances, none, as before.
    let one = ending_on(shape(asked), "stopped", "ask", "stop", "q");
    assert_eq!(said(&one), Vec::<String>::new());
    let both = ending_on(one.clone(), "skipped", "ask", "skip", "q");
    assert_eq!(said(&both), Vec::<String>::new());
    let repeated = "the branches 'stop' and 'skip' of the router 'ask' name the same instances";
    assert_eq!(said(&shape(asked)), [repeated]);

    // What no run could end on: a branch not declared, one naming an instance, an input not
    // declared, and a branch of what is no router.
    let ends = "the workflow 'workflow' ends at 'stopped'";
    for (router, branch, input, why) in [
        (
            "ask",
            "halt",
            "q",
            "on the branch 'halt' of 'ask', which declares no such branch",
        ),
        (
            "ask",
            "on",
            "q",
            "on the branch 'on' of 'ask', which names 'go', and a run ended there would run nothing more: end the workflow with what runs last on that branch, or leave the branch naming no instance",
        ),
        (
            "ask",
            "stop",
            "failed",
            "with the input 'failed' of 'ask', which its node type does not declare",
        ),
        (
            "seed",
            "stop",
            "q",
            "on the branch 'stop' of 'seed', which is no router and takes no branch",
        ),
    ] {
        let workflow = ending_on(shape(&asked[1..]), "stopped", router, branch, input);
        let workflow = match (router, branch) {
            ("ask", "stop") => ending_on(shape(asked), "stopped", router, branch, input),
            _ => workflow,
        };
        assert_eq!(said(&workflow), [format!("{ends} {why}")]);
    }

    // Two endings on one branch, whatever their inputs, and a branch naming none called as an
    // instance another names - refused only where the workflow ends on a branch of that router.
    let twice = ending_on(one, "halted", "ask", "stop", "q");
    assert_eq!(
        said(&twice),
        [
            "the endings 'stopped' and 'halted' are all on the branch 'stop' of the router 'ask', so a run taking it could not tell which"
        ]
    );
    let called: &[(&str, &[&str])] = &[("go", &[]), ("on", &["go"])];
    assert_eq!(said(&shape(called)), Vec::<String>::new());
    assert_eq!(
        said(&ending_on(shape(called), "stopped", "ask", "go", "q")),
        [
            "the branch 'go' of the router 'ask' names no instance and is called as the node 'go', which another of its branches names, so an answer naming it could mean either; call it otherwise"
        ]
    );
}

#[cfg(test)]
#[test]
fn goes_on_checked() {
    // `judge` takes a list, each part ending at `none`, `kept` or `halted`; `take` reads the
    // ending it is given, and `halt` where the list was halted.
    let types = vec![
        node_type("List", &[], "note"),
        node_type("Judge", &[("item", "note")], "note").ending_in(&["none", "kept", "halted"]),
        node_type("Take", &[("input", "note")], "note"),
    ];
    let shape = |goes_on: &[&str], taken: &[(&str, &str)]| {
        let mut instances = vec![
            instance("list", "List", &[]),
            instance("judge", "Judge", &[("item", "list")]).going_on("item", goes_on),
        ];
        let mut ends = Vec::new();
        for &(name, ending) in taken {
            instances.push(instance(name, "Take", &[]).at_ending("input", "judge", ending));
            ends.push((name, name));
        }
        ending_at(definition(types.clone(), instances, &[]), &ends)
    };
    let said = |workflow: &WorkflowDefinition| -> Vec<String> {
        validate_wiring(workflow)
            .iter()
            .map(ToString::to_string)
            .collect()
    };
    let halt = ("halt", "halted");
    let untaken = |ending: &str| {
        format!(
            "the node 'judge' can end at '{ending}', and nothing takes what it makes there nor ends the workflow there"
        )
    };

    // Sound: the first ending read, or the one gone on at, or both. Naming it is taking it, and
    // it takes the first with it only where something reads it.
    for taken in [
        &[halt, ("a", "none")][..],
        &[halt, ("a", "kept")][..],
        &[halt, ("a", "none"), ("b", "kept")][..],
    ] {
        assert_eq!(said(&shape(&["kept"], taken)), Vec::<String>::new());
    }
    assert_eq!(said(&shape(&["kept"], &[halt])), [untaken("none")]);
    assert_eq!(
        said(&shape(&["kept"], &[("a", "kept")])),
        [untaken("halted")]
    );
    let mut ordered = shape(&["kept"], &[halt]);
    ordered
        .instances
        .push(instance("next", "List", &[]).after_ending("judge", "kept"));
    assert_eq!(said(&ordered), Vec::<String>::new());

    // The first ending named, one not declared, and one named where no list is taken.
    let taken = &[halt, ("a", "none"), ("b", "kept")][..];
    let names = "'item' of the node 'judge' names the ending";
    assert_eq!(
        said(&shape(&["none", "kept", "maybe"], taken)),
        [
            format!(
                "{names} 'none' its list goes on at, which its node type declares first, where a list always goes on; name the others alone"
            ),
            format!("{names} 'maybe' its list goes on at, which its node type does not declare"),
        ]
    );
    let mut whole = shape(&["kept"], taken);
    whole.instances[1].bindings[0].each = false;
    assert_eq!(
        said(&whole),
        [format!(
            "{names} 'kept' its list goes on at, where it takes no list: only a binding taken part by part does"
        )]
    );

    // Two workflow endings passing on what is made at once are one defect; two on one ending are
    // the endings on one instance, as ever; and one beside an ending that stops the list is sound.
    let passing = |passed: &[(&str, &str)]| {
        let mut workflow = shape(&["kept"], &[]);
        for &(name, ending) in passed {
            workflow = ending_at_also(workflow, name, "judge", ending);
        }
        workflow
    };
    assert_eq!(
        said(&passing(&[("x", "none"), ("y", "kept"), ("z", "halted")])),
        [
            "the endings 'x' and 'y' are all made at once when the node 'judge' has gone through its list, so a run could not tell which it reached"
        ]
    );
    assert_eq!(
        said(&passing(&[("y", "kept"), ("z", "halted")])),
        Vec::<String>::new()
    );
    assert_eq!(
        said(&passing(&[("x", "kept"), ("y", "kept"), ("z", "halted")])),
        [
            "the endings 'x' and 'y' all end with the output of the node 'judge', so a run reaching it could not tell which"
        ]
    );

    // Made on one pass, an ending gone on at and the first are no alternatives, and with the one
    // that stops the list each is; an order after one beside an input of the other is sound.
    let either = |one: &str, other: &str| {
        let mut workflow = shape(&["kept"], &[halt, ("a", one)]);
        workflow.instances[3].bindings[0]
            .alternatives
            .push(crate::workflow::Source {
                instance: "judge".to_owned(),
                input: None,
                failure: false,
                ending: Some(other.to_owned()),
            });
        workflow
    };
    assert_eq!(
        said(&either("none", "kept")),
        [
            "'input' of the node 'a' is given whichever of its sources was made on a pass, and two of them could be made on one pass: the ending 'none' of 'judge' on the passes on which 'judge' ended at 'none' and 'kept', the ending 'kept' of 'judge' on the passes on which 'judge' ended at 'none' and 'kept'"
        ]
    );
    assert_eq!(said(&either("kept", "halted")), Vec::<String>::new());
    let mut beside = shape(&["kept"], &[halt, ("a", "none")]);
    beside.instances[3] = beside.instances[3].clone().after_ending("judge", "kept");
    assert_eq!(said(&beside), Vec::<String>::new());
}

/// `workflow` also ending at `name` where `instance` ends at `passed`.
#[cfg(test)]
fn ending_at_also(
    mut workflow: WorkflowDefinition,
    name: &str,
    instance: &str,
    passed: &str,
) -> WorkflowDefinition {
    workflow.endings.push(crate::workflow::Ending {
        name: name.to_owned(),
        instance: instance.to_owned(),
        ending: Some(passed.to_owned()),
        branch: None,
        input: None,
        label: None,
    });
    workflow
}

#[cfg(test)]
#[test]
fn rounds_with_endings_checked() {
    // `find` lists what `judge` is to look at and reads back what it kept: rounds go round only
    // where no ending stops the list.
    let types = vec![
        node_type("Find", &[("seen", "note")], "note"),
        node_type("Judge", &[("item", "note")], "note").ending_in(&["none", "kept", "asked"]),
        node_type("Take", &[("input", "note")], "note"),
    ];
    let shape = |goes_on: &[&str]| {
        let mut judge = instance("judge", "Judge", &[("item", "find")]).going_on("item", goes_on);
        judge.bindings[0].rounds = Some(3);
        let take = |name: &str, ending: &str| {
            instance(name, "Take", &[]).at_ending("input", "judge", ending)
        };
        definition(
            types.clone(),
            vec![
                instance("find", "Find", &[])
                    .at_ending("seen", "judge", "kept")
                    .first("seen", ""),
                judge,
                take("a", "none"),
                take("b", "kept"),
                take("c", "asked"),
            ],
            &["b"],
        )
    };
    assert_eq!(validate_wiring(&shape(&["kept", "asked"])), vec![]);
    assert_eq!(
        validate_wiring(&shape(&["kept"])),
        [WiringDefect::RoundsOffACycle {
            instance: "judge".to_owned(),
            parameter: "item".to_owned(),
        }]
    );
}

#[cfg(test)]
#[test]
fn suppliers_beside_endings_checked() {
    // `judge` sorts a list, and `last` reads the global `note`: supplied by `judge` itself, which
    // ends in several ways, by a step reading what it kept, or by one coming after that.
    let shape = |endings: &[&str], supplier: &str| {
        let types = vec![
            node_type("List", &[], "item"),
            node_type("Judge", &[("item", "item")], "note").ending_in(endings),
            node_type("Step", &[("input", "note")], "note"),
            node_type("Src", &[], "note"),
            node_type("Use", &[], "note").with_globals(&["note"]),
        ];
        let mut instances = vec![
            instance("list", "List", &[]),
            instance("judge", "Judge", &[("item", "list")]).going_on("item", &["kept"]),
            instance("kept", "Step", &[]).at_ending("input", "judge", "kept"),
            instance("next", "Src", &[]).after_ending("judge", "kept"),
            instance("last", "Use", &[]),
        ];
        if endings.contains(&"halted") {
            instances.push(instance("halt", "Step", &[]).at_ending("input", "judge", "halted"));
        }
        let workflow = definition(types, instances, &["last"]);
        told(&supplying(workflow, &[("note", supplier)]))
    };

    // Where no ending stops the list both run exactly once; `judge` still says not which of its
    // endings a reader is given.
    let sorting: &[&str] = &["none", "kept"];
    assert_eq!(shape(sorting, "kept"), [""; 0]);
    assert_eq!(shape(sorting, "next"), [""; 0]);
    let ends = shape(sorting, "judge");
    assert_eq!(ends.len(), 1, "{ends:?}");
    assert!(
        ends[0].starts_with("the node 'judge' supplies the global 'note'"),
        "{ends:?}"
    );

    // Where one may stop it, neither is sure to run.
    for supplier in ["kept", "next"] {
        assert_eq!(
            shape(&["none", "kept", "halted"], supplier),
            [format!(
                "the node '{supplier}' supplies the global 'note', which a run has one context of, and runs on the passes on which 'judge' ended at 'none' and 'kept', where only a node on the run's one pass runs exactly once"
            )]
        );
    }
}

#[test]
fn uses_resolved() {
    let types = vec![
        node_type("source", &[], "note"),
        // A name no provider accepts as a tool's, which a script may call all the same.
        node_type("look up", &[("query", "note")], "note").ending_in(&["found", "none"]),
        node_type("fork", &[("input", "note")], "note").routing(),
    ];
    let using = |uses: &[&str]| {
        definition(
            types.clone(),
            vec![instance("a", "source", &[]).with_uses(uses)],
            &["a"],
        )
    };
    assert_eq!(validate_wiring(&using(&["look up", "look up"])), []);

    let report = validate_wiring(&using(&["ghost", "fork", "ghost", "look up"]));
    assert_eq!(
        report,
        [
            WiringDefect::UnresolvedUse {
                instance: "a".to_owned(),
                unresolved: "ghost".to_owned(),
            },
            WiringDefect::RouterUsed {
                instance: "a".to_owned(),
                router: "fork".to_owned(),
            },
        ]
    );
    let said: Vec<String> = report.iter().map(ToString::to_string).collect();
    assert_eq!(
        said,
        [
            "the script of the node 'a' uses 'ghost', which this workflow does not carry",
            "the script of the node 'a' uses 'fork', a router, which makes nothing to give back",
        ]
    );
    let places: Vec<(Option<&str>, Option<&str>)> = report
        .iter()
        .map(|defect| (defect.instance(), defect.call()))
        .collect();
    assert_eq!(
        places,
        [(Some("a"), Some("ghost")), (Some("a"), Some("fork"))]
    );
}

#[cfg(test)]
#[test]
fn inputs_taken_checked() {
    // `judge` takes the items of `list` part by part beside `about`, ending at `fine` or `odd`;
    // `reader` takes an input of it, and `odd` takes what it makes there.
    let types = || {
        vec![
            node_type("Src", &[], "note"),
            node_type("List", &[("more", "note")], "item"),
            node_type("Judge", &[("item", "item"), ("about", "note")], "note")
                .ending_in(&["fine", "odd"])
                .with_globals(&["rules"]),
            node_type("Look", &[("item", "item"), ("about", "note")], "note"),
            node_type("Take", &[("x", "note")], "note"),
            node_type("TakeItems", &[("x", "item")], "note"),
            node_type("TakeRules", &[("x", "rules")], "note"),
            node_type("Route", &[("x", "note")], "note").routing(),
        ]
    };
    let judging = |reader: NodeInstance| {
        let instances = vec![
            instance("seed", "Src", &[]),
            instance("list", "List", &[("more", "seed")]),
            instance("judge", "Judge", &[("item", "list"), ("about", "seed")]).each("item"),
            instance("fine", "Take", &[]).at_ending("x", "judge", "fine"),
            instance("odd", "Take", &[]).at_ending("x", "judge", "odd"),
            reader,
        ];
        let workflow = definition(types(), instances, &[]);
        ending_at(
            workflow,
            &[("fine", "fine"), ("odd", "odd"), ("reader", "reader")],
        )
    };
    let reader = |of: &str| instance("reader", of, &[]);
    let told = |workflow: &WorkflowDefinition| -> Vec<String> {
        validate_wiring(workflow)
            .iter()
            .map(ToString::to_string)
            .collect()
    };
    for (own, said) in [
        // Whichever was reached, or at one of them; the list as the type its parts are of.
        (reader("Take").taking("x", "judge", "about"), None),
        (
            reader("Take")
                .taking("x", "judge", "about")
                .input_ending("x", "odd"),
            None,
        ),
        (reader("TakeItems").taking("x", "judge", "item"), None),
        (
            reader("Take").taking("x", "judge", "item"),
            Some(
                "'x' of the node 'reader' is declared for 'note', and what is wired to it produces 'item'",
            ),
        ),
        // One it does not declare, a global it reads among them.
        (
            reader("Take").taking("x", "judge", "matter"),
            Some(
                "'x' of the node 'reader' takes the input 'matter' of 'judge', which is no parameter its node type declares",
            ),
        ),
        (
            reader("TakeRules").taking("x", "judge", "rules"),
            Some(
                "'x' of the node 'reader' takes the input 'rules' of 'judge', which is no parameter its node type declares",
            ),
        ),
        // At an ending its node type does not declare.
        (
            reader("Take")
                .taking("x", "judge", "about")
                .input_ending("x", "maybe"),
            Some(
                "'x' of the node 'reader' reads 'judge' where it ends at 'maybe', an ending its node type does not declare",
            ),
        ),
        (
            reader("Take")
                .taking("x", "seed", "x")
                .input_ending("x", "fine"),
            Some(
                "'x' of the node 'reader' takes the input 'x' of 'seed', which is no parameter its node type declares",
            ),
        ),
    ] {
        let defects = told(&judging(own));
        match said {
            None => assert_eq!(defects, [""; 0]),
            Some(said) => assert_eq!(defects.first().map(String::as_str), Some(said)),
        }
    }

    // An input read at an ending takes it, as nothing else does; one read whichever was reached
    // takes none.
    let mut alone = judging(
        reader("Take")
            .taking("x", "judge", "about")
            .input_ending("x", "odd"),
    );
    alone.instances.remove(4);
    alone.endings.remove(1);
    assert_eq!(told(&alone), [""; 0]);
    alone.instances[4].bindings[0].ending = None;
    assert_eq!(
        told(&alone),
        [
            "the node 'judge' can end at 'odd', and nothing takes what it makes there nor ends the workflow there"
        ]
    );

    // A router ends in no named way, an input of it taken or not.
    let mut routed = judging(reader("Take").taking("x", "gate", "x"));
    let gate = instance("gate", "Route", &[("x", "seed")]).branching(&[("on", &["reader"])]);
    routed.instances.push(gate);
    assert_eq!(told(&routed), [""; 0]);
    routed.instances[5].bindings[0].ending = Some("on".to_owned());
    assert_eq!(
        told(&routed),
        [
            "'x' of the node 'reader' reads 'gate' where it ends at 'on', an ending its node type does not declare"
        ]
    );

    // Taken in rounds the list is read by nothing, alone, among several sources or as an ending's;
    // another input of that step, and one of the step making the list, are read as anywhere.
    let in_rounds = |reader: NodeInstance| {
        let mut look =
            instance("look", "Look", &[("item", "list"), ("about", "seed")]).each("item");
        look.bindings[0].rounds = Some(3);
        let instances = vec![
            instance("seed", "Src", &[]),
            instance("list", "List", &[("more", "look")]).first("more", ""),
            look,
            reader,
        ];
        definition(types(), instances, &["reader"])
    };
    let why = "a list it takes in rounds: what it gives back holds the parts of every round so far, and one round's list beside them would pair the wrong ones";
    let refused = format!("'x' of the node 'reader' takes the input 'item' of 'look', {why}");
    let taken = || reader("TakeItems").taking("x", "look", "item");
    assert_eq!(told(&in_rounds(taken())), [refused.as_str()]);
    let mut several = taken();
    several.bindings[0].alternatives = several.bindings[0]
        .sources()
        .iter()
        .map(|&(source, input, _, _)| crate::workflow::Source {
            instance: source.to_owned(),
            input: input.map(str::to_owned),
            failure: false,
            ending: None,
        })
        .collect();
    assert_eq!(told(&in_rounds(several)), [refused.clone(), refused]);
    for (source, input) in [("look", "about"), ("list", "more")] {
        let reading = reader("Take").taking("x", source, input);
        assert_eq!(told(&in_rounds(reading)), [""; 0]);
    }

    // A workflow's ending is held to the same.
    let ending = |mut workflow: WorkflowDefinition, instance: &str, input: &str| {
        workflow = ending_at(workflow, &[("end", instance)]);
        workflow.endings[0].input = Some(input.to_owned());
        told(&workflow)
    };
    let round = || in_rounds(reader("Take").taking("x", "look", "about"));
    assert_eq!(ending(round(), "look", "about"), [""; 0]);
    assert_eq!(
        ending(round(), "look", "item"),
        [format!(
            "the workflow 'workflow' ends at 'end' with the input 'item' of 'look', {why}"
        )]
    );
    assert_eq!(
        ending(round(), "look", "matter"),
        [
            "the workflow 'workflow' ends at 'end' with the input 'matter' of 'look', which is no parameter its node type declares"
        ]
    );
    let mut gated = round();
    let gate = instance("gate", "Route", &[("x", "seed")]).branching(&[("on", &[])]);
    gated.instances.push(gate);
    assert_eq!(
        ending(gated, "gate", "x"),
        [
            "the workflow 'workflow' ends at 'end' with the router 'gate', which makes no output and ends in no named way; name the branch it ends on and the input it ends with"
        ]
    );

    // Two endings told apart by the input alone are both reached at once.
    let mut both = ending_at(round(), &[("found", "look"), ("asked", "look")]);
    both.endings[1].input = Some("about".to_owned());
    assert_eq!(told(&both).len(), 1);

    // A step reading of another what it was given, which waits on it, has no first pass; with its
    // first context declared it has.
    let circle = |first: bool| {
        let mut one = instance("one", "Take", &[]).taking("x", "two", "x");
        if first {
            one = one.first("x", "");
        }
        definition(
            types(),
            vec![one, instance("two", "Take", &[("x", "one")])],
            &["two"],
        )
    };
    assert_eq!(told(&circle(false)).len(), 1);
    assert_eq!(told(&circle(true)), [""; 0]);
}

#[test]
fn argument_bindings_checked() {
    let types = vec![
        node_type("source", &[], "note"),
        node_type("pair", &[("left", "note"), ("right", "note")], "note"),
        node_type("route", &[("left", "note")], "note").routing(),
    ];
    let pair = |name: &str| instance(name, "pair", &[]);
    let shape = |instances: Vec<NodeInstance>| {
        let mut every = vec![instance("s", "source", &[])];
        every.extend(instances);
        definition(types.clone(), every, &["s"])
    };
    // Taken part by part beside another taken whole, and beside one nothing binds.
    let sound = instance("one", "pair", &[("right", "s")]).each_argument("left");
    assert_eq!(validate_wiring(&shape(vec![sound])), []);
    let sound = pair("one").each_argument("left");
    assert_eq!(validate_wiring(&shape(vec![sound])), []);

    // No source is no instance, one of no name among them: neither its failed parts nor a cycle.
    let unnamed = instance("", "pair", &[("left", "s"), ("right", "one")])
        .each("left")
        .failing("left", "lost");
    let taking = instance("one", "pair", &[("right", "s")]).each_argument("left");
    assert_eq!(validate_wiring(&shape(vec![unnamed, taking])), []);

    // As a binding of a source is: one at most, by no router, once for a parameter its type has.
    let mut twice = instance("twice", "pair", &[("left", "s")]);
    twice = twice.each_argument("left");
    let wrong = shape(vec![
        pair("two").each_argument("left").each_argument("right"),
        instance("router", "route", &[]).each_argument("left"),
        twice,
        pair("lost").each_argument("middle"),
        pair("alike").each_argument("left").failing("left", "note"),
    ]);
    let defects = validate_wiring(&wrong);
    assert_eq!(
        defects,
        [
            WiringDefect::EachTwice {
                instance: "two".to_owned(),
                parameters: vec!["left".to_owned(), "right".to_owned()],
            },
            WiringDefect::EachUnfit {
                instance: "router".to_owned(),
                parameter: "left".to_owned(),
            },
            bound_twice("twice", "left"),
            undeclared("lost", "middle"),
            WiringDefect::FailedUnfit {
                instance: "alike".to_owned(),
                parameter: "left".to_owned(),
            },
        ]
    );
    assert_eq!(
        defects[1].to_string(),
        "'left' of the node 'router' is taken part by part, and only a node's output, bound with no input and no first context, or the workflow's argument can be, by a node that does not route"
    );
}
