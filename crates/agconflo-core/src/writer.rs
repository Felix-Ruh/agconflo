//! The topology writer: a definition put into the workflow document it was read
//! from, by editing that document in place - a value only where it differs,
//! with what surrounds it kept, and a table only where one was added or removed.

use std::collections::HashSet;
use std::fmt;

use toml_edit::{Array, InlineTable, Item, Table, TableLike, Value};

use crate::reader::WorkflowDocument;
use crate::workflow::{
    After, Binding, Branch, Ending, EndingBranch, GlobalSource, NodeInstance, WorkflowDefinition,
};

/// Puts `definition` into `document`, or refuses to write it at all, naming
/// every shape it holds that a workflow document cannot express.
///
/// What is written is the definition's name, instances, bindings, calls and
/// output; its node types are not. Instances and bindings the document already
/// holds keep their place, ones the definition adds are appended, and an
/// instance it no longer holds goes with everything written under it and the
/// comments above and beside it. A refusal leaves the document exactly as it
/// was, and a wiring defect is written rather than refused.
// @Every change written into the document and nothing refused but the unwritable,IMPL_WRITER_EDIT,impl,[CREQ_WRITER_WRITES],[DEC_TOPOLOGY_IN_TOML, DEC_TYPES_IN_OWN_DOCUMENTS, DEC_DOCUMENT_KEEPS_ITS_ORDER]
pub fn write_workflow(
    document: &mut WorkflowDocument,
    definition: &WorkflowDefinition,
) -> Result<(), UnwritableDefinition> {
    let shapes = unwritable_shapes(definition);
    if !shapes.is_empty() {
        return Err(UnwritableDefinition { shapes });
    }

    let root = document.toml.as_table_mut();
    set_value(root, "name", Value::from(definition.name.as_str()));
    match definition.designated_outputs.first() {
        Some(output) => set_value(root, "output", Value::from(output.as_str())),
        None => {
            root.remove("output");
        }
    }
    write_endings(root, &definition.endings);
    write_globals(root, &definition.globals);
    write_instances(root, &definition.instances);
    Ok(())
}

/// `endings` written under `endings` in `root`, left as written where the document holds them
/// already, and removed where there are none.
// @A workflow's endings written in place of its output,IMPL_WRITER_ENDINGS,impl,[CREQ_WRITER_WRITES_ENDINGS],[DEC_ENDINGS_DECLARED_BY_THE_WORKFLOW]
fn write_endings(root: &mut dyn TableLike, endings: &[Ending]) {
    if endings.is_empty() {
        root.remove("endings");
        return;
    }
    if root
        .get("endings")
        .is_some_and(|written| written_endings(written) == endings)
    {
        return;
    }
    let mut table = InlineTable::new();
    for ending in endings {
        let plain = ending.ending.is_none() && ending.branch.is_none() && ending.input.is_none();
        let value = if plain && ending.label.is_none() {
            Value::from(ending.instance.as_str())
        } else {
            let mut entry = InlineTable::new();
            entry.insert("from", Value::from(ending.instance.as_str()));
            if let Some(passed) = &ending.ending {
                entry.insert("ending", Value::from(passed.as_str()));
            }
            // @A branch a workflow ends on written with its input,IMPL_WRITER_ENDING_BRANCH,impl,[CREQ_WRITER_WRITES_ENDING_BRANCH],[DEC_WORKFLOW_ENDS_ON_A_BRANCH]
            if let Some(on) = &ending.branch {
                entry.insert("branch", Value::from(on.branch.as_str()));
                entry.insert("input", Value::from(on.input.as_str()));
            }
            // @The input a workflow ends with written in its ending,IMPL_WRITER_ENDING_INPUT,impl,[CREQ_WRITER_WRITES_ENDING_INPUT],[DEC_ENDING_GIVES_AN_INPUT]
            if let Some(input) = &ending.input {
                entry.insert("input", Value::from(input.as_str()));
            }
            if let Some(label) = &ending.label {
                entry.insert("label", Value::from(label.as_str()));
            }
            Value::InlineTable(entry)
        };
        table.insert(&ending.name, value);
    }
    root.insert("endings", Item::Value(Value::InlineTable(table)));
}

/// `globals` written under `globals` in `root`, each the type keying its instance: an entry left as
/// written where the document holds it already, one gone removed and one added put last. The last
/// one gone removes the key.
// @A workflow's globals written back entry by entry,IMPL_WRITER_GLOBALS,impl,[CREQ_WRITER_WRITES_GLOBALS],[DEC_GLOBAL_FROM_AN_INSTANCE_OR_AN_ARGUMENT, DEC_DOCUMENT_KEEPS_ITS_ORDER]
fn write_globals(root: &mut dyn TableLike, globals: &[GlobalSource]) {
    if globals.is_empty() {
        let written = root.get("globals").and_then(Item::as_table_like);
        if written.is_some_and(|written| !written.is_empty()) {
            root.remove("globals");
        }
        return;
    }
    if !root.contains_key("globals") {
        root.insert(
            "globals",
            Item::Value(Value::InlineTable(InlineTable::new())),
        );
    }
    let Some(table) = root.get_mut("globals").and_then(Item::as_table_like_mut) else {
        unreachable!("a workflow document read without refusal keeps its globals in a table");
    };
    let kept: HashSet<&str> = globals
        .iter()
        .map(|global| global.context_type.as_str())
        .collect();
    remove_all_but(table, &kept);
    for global in globals {
        set_value(
            table,
            global.context_type.as_str(),
            Value::from(global.instance.as_str()),
        );
    }
}

/// The endings `item` holds as a workflow document writes them, in the order written.
fn written_endings(item: &Item) -> Vec<Ending> {
    let Some(table) = item.as_table_like() else {
        return Vec::new();
    };
    table
        .iter()
        .filter_map(|(name, entry)| {
            let text = |table: &dyn TableLike, key: &str| {
                table.get(key).and_then(Item::as_str).map(str::to_owned)
            };
            let Some(instance) = entry.as_str() else {
                let entry = entry.as_table_like()?;
                let (branch, input) = (text(entry, "branch"), text(entry, "input"));
                return Some(Ending {
                    name: name.to_owned(),
                    instance: text(entry, "from")?,
                    ending: text(entry, "ending"),
                    input: input.clone().filter(|_| branch.is_none()),
                    branch: branch
                        .zip(input)
                        .map(|(branch, input)| EndingBranch { branch, input }),
                    label: text(entry, "label"),
                });
            };
            Some(Ending {
                name: name.to_owned(),
                instance: instance.to_owned(),
                ending: None,
                branch: None,
                input: None,
                label: None,
            })
        })
        .collect()
}

/// Every shape `definition` holds that a workflow document cannot express, each named once: two
/// instances under one name, a parameter bound twice, parts beside alternatives, a failed part's
/// type without parts, and more than one output.
// @Every unwritable shape named before anything is edited,IMPL_WRITER_REFUSE,impl,[CREQ_WRITER_UNWRITABLE_REFUSED],[DEC_NAMES_AS_KEYS, DEC_ONE_OUTPUT_KEY, DEC_ALTERNATIVES_WHERE_THE_RUN_GOES_ON, DEC_ITEM_FAILURE_DECLARED_ON_THE_BINDING]
fn unwritable_shapes(definition: &WorkflowDefinition) -> Vec<UnwritableShape> {
    let mut shapes = Vec::new();

    let mut named = HashSet::new();
    let mut repeated = HashSet::new();
    for instance in &definition.instances {
        if !named.insert(instance.name.as_str()) && repeated.insert(instance.name.as_str()) {
            shapes.push(UnwritableShape::RepeatedInstance {
                instance: instance.name.clone(),
            });
        }
    }

    for instance in &definition.instances {
        let mut bound = HashSet::new();
        let mut twice = HashSet::new();
        for binding in &instance.bindings {
            if !bound.insert(binding.parameter.as_str()) && twice.insert(binding.parameter.as_str())
            {
                shapes.push(UnwritableShape::RepeatedBinding {
                    instance: instance.name.clone(),
                    parameter: binding.parameter.clone(),
                });
            }
            if !binding.alternatives.is_empty() && binding.each {
                shapes.push(UnwritableShape::BesideAlternatives {
                    instance: instance.name.clone(),
                    parameter: binding.parameter.clone(),
                });
            }
            if binding.failed.is_some() && !binding.each {
                shapes.push(UnwritableShape::FailedWithoutEach {
                    instance: instance.name.clone(),
                    parameter: binding.parameter.clone(),
                });
            }
            // @Rounds a document cannot hold refused,IMPL_WRITER_ROUNDS_UNFIT,impl,[CREQ_WRITER_WRITES_ROUNDS],[DEC_ROUNDS_DECLARED_ON_THE_EACH_BINDING]
            if binding
                .rounds
                .is_some_and(|cap| cap == 0 || i64::try_from(cap).is_err() || !binding.each)
            {
                shapes.push(UnwritableShape::RoundsUnfit {
                    instance: instance.name.clone(),
                    parameter: binding.parameter.clone(),
                });
            }
            // @The most parts of a list that a document cannot hold refused,IMPL_WRITER_MOST_UNFIT,impl,[CREQ_WRITER_WRITES_MOST],[DEC_LIST_TAKEN_SHORT_BY_ITS_BINDING]
            let whole = |most: u64| most > 0 && i64::try_from(most).is_ok();
            if binding
                .most
                .is_some_and(|most| !whole(most) || !binding.each || binding.rounds.is_some())
            {
                shapes.push(UnwritableShape::MostUnfit {
                    instance: instance.name.clone(),
                    parameter: binding.parameter.clone(),
                });
            }
            // @Endings a list goes on at that a document cannot hold refused,IMPL_WRITER_GOES_ON_UNFIT,impl,[CREQ_WRITER_WRITES_GOES_ON],[DEC_LIST_GOES_ON_AT_NAMED_ENDINGS]
            let distinct: HashSet<&String> = binding.goes_on.iter().collect();
            if distinct.len() < binding.goes_on.len()
                || !(binding.each || binding.goes_on.is_empty())
            {
                shapes.push(UnwritableShape::GoesOnUnfit {
                    instance: instance.name.clone(),
                    parameter: binding.parameter.clone(),
                });
            }
            // @An argument taken beside what a document cannot write with it refused,IMPL_WRITER_BESIDE_ARGUMENT,impl,[CREQ_WRITER_WRITES_ARGUMENT],[DEC_ARGUMENT_TAKEN_PART_BY_PART]
            let of_a_source = !binding.source.is_empty()
                || !binding.alternatives.is_empty()
                || binding.input.is_some()
                || binding.first.is_some()
                || binding.otherwise.is_some()
                || binding.failure
                || binding.rounds.is_some()
                || binding.ending.is_some();
            if binding.argument && of_a_source {
                shapes.push(UnwritableShape::BesideArgument {
                    instance: instance.name.clone(),
                    parameter: binding.parameter.clone(),
                });
            }
            // @A failure taken beside what a document cannot write with it refused,IMPL_WRITER_BESIDE_FAILURE,impl,[CREQ_WRITER_UNWRITABLE_REFUSED],[DEC_PASS_FAILURE_DECLARED_ON_THE_INSTANCE]
            let beside = binding.failure
                && (binding.input.is_some()
                    || (binding.alternatives.is_empty()
                        && (binding.first.is_some() || binding.otherwise.is_some()))
                    || binding.each
                    || binding.failed.is_some());
            if beside
                || binding
                    .alternatives
                    .iter()
                    .any(|source| source.failure && source.input.is_some())
            {
                shapes.push(UnwritableShape::BesideFailure {
                    instance: instance.name.clone(),
                    parameter: binding.parameter.clone(),
                });
            }
            // @An ending beside a failure refused,IMPL_WRITER_ENDING_BESIDE,impl,[CREQ_WRITER_WRITES_NODE_ENDINGS],[DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE]
            if binding
                .sources()
                .iter()
                .any(|&(_, _, failure, ending)| ending.is_some() && failure)
            {
                shapes.push(UnwritableShape::EndingBeside {
                    instance: instance.name.clone(),
                    parameter: binding.parameter.clone(),
                });
            }
        }
    }

    // @A global supplied twice refused,IMPL_WRITER_GLOBAL_TWICE,impl,[CREQ_WRITER_WRITES_GLOBALS],[DEC_GLOBAL_FROM_AN_INSTANCE_OR_AN_ARGUMENT]
    for (at, global) in definition.globals.iter().enumerate() {
        let earlier = definition.globals[..at]
            .iter()
            .filter(|earlier| earlier.context_type == global.context_type)
            .count();
        if earlier == 1 {
            shapes.push(UnwritableShape::RepeatedGlobal {
                global: global.context_type.as_str().to_owned(),
            });
        }
    }

    if definition.designated_outputs.len() > 1 {
        shapes.push(UnwritableShape::SeveralOutputs {
            designated: definition.designated_outputs.clone(),
        });
    }
    // @An output beside endings refused,IMPL_WRITER_ENDINGS_BESIDE_OUTPUT,impl,[CREQ_WRITER_WRITES_ENDINGS],[DEC_ENDINGS_DECLARED_BY_THE_WORKFLOW]
    if !definition.endings.is_empty() && !definition.designated_outputs.is_empty() {
        shapes.push(UnwritableShape::EndingsBesideOutput);
    }
    shapes.extend(
        definition
            .endings
            .iter()
            .filter(|own| own.branch.is_some() && (own.ending.is_some() || own.input.is_some()))
            .map(|ending| UnwritableShape::EndingBesideBranch {
                ending: ending.name.clone(),
            }),
    );
    shapes
}

/// The instances table made to hold exactly `instances`: stale ones removed,
/// kept ones edited, new ones appended.
fn write_instances(root: &mut Table, instances: &[NodeInstance]) {
    if instances.is_empty() && !root.contains_key("instances") {
        return;
    }
    if !root.contains_key("instances") {
        root.insert("instances", Item::Table(implicit_table()));
    }
    let Some(table) = root.get_mut("instances").and_then(Item::as_table_like_mut) else {
        // The reader refuses a document whose instances are not a table, and
        // nothing here writes one, so a document handed over cannot hold that.
        unreachable!("a workflow document read without refusal keeps its instances in a table");
    };

    let kept: HashSet<&str> = instances
        .iter()
        .map(|instance| instance.name.as_str())
        .collect();
    remove_all_but(table, &kept);

    for instance in instances {
        match table
            .get_mut(&instance.name)
            .and_then(Item::as_table_like_mut)
        {
            Some(written) => write_instance(written, instance),
            None => {
                table.insert(&instance.name, new_instance(instance));
            }
        }
    }
}

/// One instance the document already holds, edited to match `instance`.
fn write_instance(written: &mut dyn TableLike, instance: &NodeInstance) {
    set_value(
        written,
        "node_type",
        Value::from(instance.node_type.as_str()),
    );

    write_bindings(written, &instance.bindings);
    write_names(written, "calls", &instance.calls);
    write_names(written, "uses", &instance.uses);
    write_branches(written, &instance.branches);
    write_after(written, &instance.after);
    // @An instance's failure type written as failed,IMPL_WRITER_INSTANCE_FAILED,impl,[CREQ_WRITER_WRITES],[DEC_PASS_FAILURE_DECLARED_ON_THE_INSTANCE]
    match &instance.failed {
        Some(failed) => set_value(written, "failed", Value::from(failed.as_str())),
        None => {
            written.remove("failed");
        }
    }
    // @An instance's label written as label,IMPL_WRITER_INSTANCE_LABEL,impl,[CREQ_WRITER_WRITES_LABEL],[DEC_LABEL_ON_INSTANCES_AND_BINDINGS]
    match &instance.label {
        Some(label) => set_value(written, "label", Value::from(label.as_str())),
        None => {
            written.remove("label");
        }
    }
    // @A router's default branch written as default,IMPL_WRITER_DEFAULT,impl,[CREQ_WRITER_WRITES_DEFAULT],[DEC_DEFAULT_ROUTE_WHERE_NOBODY_ANSWERS]
    match &instance.default {
        Some(default) => set_value(written, "default", Value::from(default.as_str())),
        None => {
            written.remove("default");
        }
    }
}

/// The branches of one instance made to be exactly `branches`: ones naming the
/// same instances under the same names in the same order are left alone
/// however they are written, others replaced whole as an inline table, and none
/// removes the key.
// @A router's branches written as the definition declares them,IMPL_WRITER_BRANCHES,impl,[CREQ_WRITER_WRITES],[DEC_ROUTER_BRANCHES_DECLARED]
fn write_branches(written: &mut dyn TableLike, branches: &[Branch]) {
    if branches.is_empty() {
        written.remove("branches");
        return;
    }
    let unchanged = written
        .get("branches")
        .and_then(Item::as_table_like)
        .is_some_and(|table| {
            table.len() == branches.len()
                && table.iter().zip(branches).all(|((name, item), branch)| {
                    name == branch.name
                        && item.as_array().is_some_and(|written| {
                            same(
                                &Value::Array(written.clone()),
                                &Value::Array(array(&branch.instances)),
                            )
                        })
                })
        });
    if !unchanged {
        written.insert(
            "branches",
            Item::Value(Value::InlineTable(branch_table(branches))),
        );
    }
}

/// `branches` as an inline table keying each branch's instances by its name.
fn branch_table(branches: &[Branch]) -> InlineTable {
    let mut table = InlineTable::new();
    for branch in branches {
        table.insert(&branch.name, Value::Array(array(&branch.instances)));
    }
    table
}

/// The node types one instance lists under `under` made to be exactly `names`, in their order: a
/// list naming the same in the same order is left alone however it is written, another replaced
/// whole, and an empty one removes the key.
// @An instance's calls written as the definition lists them,IMPL_WRITER_CALLS,impl,[CREQ_WRITER_WRITES, CREQ_WRITER_WRITES_USES],[DEC_USES_APART_FROM_CALLS]
fn write_names(written: &mut dyn TableLike, under: &str, names: &[String]) {
    if names.is_empty() {
        written.remove(under);
        return;
    }
    set_value(written, under, Value::Array(array(names)));
}

/// The orders of one instance made to be exactly `after`, in their order: a list naming the
/// same instances with the same endings and labels is left alone however it is written, another
/// replaced whole, and none removes the key.
// @An instance's orders written as after,IMPL_WRITER_AFTER,impl,[CREQ_WRITER_WRITES_AFTER],[DEC_ORDER_WRITTEN_AS_AFTER]
fn write_after(written: &mut dyn TableLike, after: &[After]) {
    if after.is_empty() {
        written.remove("after");
        return;
    }
    set_value(written, "after", Value::Array(orders(after)));
}

/// `after` as an array: an order with neither ending nor label as the instance's name, another as
/// a table of `from` and those it has.
// @An order's ending written with it,IMPL_WRITER_ORDER_ENDING,impl,[CREQ_WRITER_WRITES_ORDER_ENDING],[DEC_ORDER_AFTER_AN_ENDING]
fn orders(after: &[After]) -> Array {
    after
        .iter()
        .map(|order| {
            if order.ending.is_none() && order.label.is_none() {
                return Value::from(order.instance.as_str());
            }
            let mut table = InlineTable::new();
            table.insert("from", Value::from(order.instance.as_str()));
            for (key, text) in [("ending", &order.ending), ("label", &order.label)] {
                if let Some(text) = text {
                    table.insert(key, Value::from(text.as_str()));
                }
            }
            Value::InlineTable(table)
        })
        .collect()
}

/// The bindings of one instance made to be exactly `bindings`.
fn write_bindings(written: &mut dyn TableLike, bindings: &[Binding]) {
    if !written.contains_key("bindings") {
        if !bindings.is_empty() {
            written.insert(
                "bindings",
                Item::Value(Value::InlineTable(inline(bindings))),
            );
        }
        return;
    }
    let Some(table) = written
        .get_mut("bindings")
        .and_then(Item::as_table_like_mut)
    else {
        unreachable!("a workflow document read without refusal keeps its bindings in a table");
    };

    let kept: HashSet<&str> = bindings
        .iter()
        .map(|binding| binding.parameter.as_str())
        .collect();
    remove_all_but(table, &kept);
    for binding in bindings {
        set_value(table, &binding.parameter, bound(binding));
    }
}

/// What a binding is written as: the name of the instance whose output it carries, a table of it,
/// the input taken, the first context's text and `each = true`, as it has them, or for one naming
/// several sources a table holding `either`, each source written as a binding naming it alone.
// @A binding written as a name or as a table of from and input,IMPL_WRITER_ROUTED_INPUT,impl,[CREQ_WRITER_WRITES],[DEC_ROUTED_INPUT_BOUND_BY_TABLE, DEC_FIRST_CONTEXT_DECLARED, DEC_EACH_DECLARED_ON_THE_BINDING, DEC_ALTERNATIVES_WHERE_THE_RUN_GOES_ON]
fn bound(binding: &Binding) -> Value {
    if !binding.alternatives.is_empty() {
        let mut either = Array::new();
        for (source, input, failure, ending) in binding.sources() {
            match input {
                None if failure => either.push(Value::InlineTable(failure_of(source))),
                None if ending.is_none() => either.push(source),
                // @A source naming the ending it takes written with it,IMPL_WRITER_SOURCE_ENDING,impl,[CREQ_WRITER_WRITES_NODE_ENDINGS, CREQ_WRITER_WRITES],[DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE, DEC_INPUT_OF_ANY_STEP]
                _ => {
                    let mut table = InlineTable::new();
                    table.insert("from", Value::from(source));
                    for (key, named) in [("input", input), ("ending", ending)] {
                        if let Some(named) = named {
                            table.insert(key, Value::from(named));
                        }
                    }
                    either.push(Value::InlineTable(table));
                }
            }
        }
        let mut table = InlineTable::new();
        table.insert("either", Value::Array(either));
        texts_beside(&mut table, binding);
        return labelled(table, binding);
    }
    // @A binding taking an instance's failure written as failure,IMPL_WRITER_FAILURE_SOURCE,impl,[CREQ_WRITER_WRITES],[DEC_PASS_FAILURE_DECLARED_ON_THE_INSTANCE]
    if binding.failure {
        return labelled(failure_of(&binding.source), binding);
    }
    if !binding.argument
        && binding.input.is_none()
        && binding.first.is_none()
        && binding.otherwise.is_none()
        && !binding.each
        && binding.label.is_none()
        && binding.rounds.is_none()
        && binding.ending.is_none()
    {
        return Value::from(binding.source.as_str());
    }
    let mut table = InlineTable::new();
    // @A binding taking the workflow's argument written as argument,IMPL_WRITER_ARGUMENT,impl,[CREQ_WRITER_WRITES_ARGUMENT],[DEC_ARGUMENT_TAKEN_PART_BY_PART]
    if binding.argument {
        table.insert("argument", Value::from(true));
    } else {
        table.insert("from", Value::from(binding.source.as_str()));
    }
    if let Some(input) = &binding.input {
        table.insert("input", Value::from(input.as_str()));
    }
    // @A binding's ending written with it,IMPL_WRITER_BINDING_ENDING,impl,[CREQ_WRITER_WRITES_NODE_ENDINGS],[DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE]
    if let Some(ending) = &binding.ending {
        table.insert("ending", Value::from(ending.as_str()));
    }
    texts_beside(&mut table, binding);
    if binding.each {
        table.insert("each", Value::from(true));
    }
    // @What a failed part is written beside each,IMPL_WRITER_FAILED,impl,[CREQ_WRITER_WRITES],[DEC_ITEM_FAILURE_DECLARED_ON_THE_BINDING]
    if let Some(failed) = &binding.failed {
        table.insert("failed", Value::from(failed.as_str()));
    }
    // @The endings a list goes on at written beside each,IMPL_WRITER_GOES_ON,impl,[CREQ_WRITER_WRITES_GOES_ON],[DEC_LIST_GOES_ON_AT_NAMED_ENDINGS]
    if !binding.goes_on.is_empty() {
        table.insert("goes_on", Value::Array(array(&binding.goes_on)));
    }
    // @The most parts of a list written beside each,IMPL_WRITER_MOST,impl,[CREQ_WRITER_WRITES_MOST],[DEC_LIST_TAKEN_SHORT_BY_ITS_BINDING]
    if let Some(most) = binding.most {
        table.insert("most", Value::from(i64::try_from(most).unwrap_or(i64::MAX)));
    }
    // @A binding's rounds written beside each,IMPL_WRITER_ROUNDS,impl,[CREQ_WRITER_WRITES_ROUNDS],[DEC_ROUNDS_DECLARED_ON_THE_EACH_BINDING]
    if let Some(rounds) = binding.rounds {
        table.insert(
            "rounds",
            Value::from(i64::try_from(rounds).unwrap_or(i64::MAX)),
        );
    }
    labelled(table, binding)
}

/// The texts `binding` declares, written into its `table`: its first context as `first` and what is
/// read otherwise as `otherwise`.
// @A binding's texts written beside its sources,IMPL_WRITER_TEXTS,impl,[CREQ_WRITER_WRITES, CREQ_WRITER_WRITES_OTHERWISE],[DEC_FIRST_CONTEXT_DECLARED, DEC_OTHERWISE_DECLARED_ON_THE_BINDING]
fn texts_beside(table: &mut InlineTable, binding: &Binding) {
    for (key, text) in [("first", &binding.first), ("otherwise", &binding.otherwise)] {
        if let Some(text) = text {
            let mut declared = InlineTable::new();
            declared.insert("text", Value::from(text.as_str()));
            table.insert(key, Value::InlineTable(declared));
        }
    }
}

/// `table`, a binding written as a table, with the binding's label as `label` where it has one.
// @A binding's label written beside what it binds,IMPL_WRITER_BINDING_LABEL,impl,[CREQ_WRITER_WRITES_LABEL],[DEC_LABEL_ON_INSTANCES_AND_BINDINGS]
fn labelled(mut table: InlineTable, binding: &Binding) -> Value {
    if let Some(label) = &binding.label {
        table.insert("label", Value::from(label.as_str()));
    }
    Value::InlineTable(table)
}

/// A source taking the failure of `instance`, as a table holding `failure` alone.
fn failure_of(instance: &str) -> InlineTable {
    let mut table = InlineTable::new();
    table.insert("failure", Value::from(instance));
    table
}

/// Every key of `table` not in `kept` removed, with whatever it holds.
fn remove_all_but(table: &mut dyn TableLike, kept: &HashSet<&str>) {
    let stale: Vec<String> = table
        .iter()
        .map(|(key, _)| key.to_owned())
        .filter(|key| !kept.contains(key.as_str()))
        .collect();
    for key in stale {
        table.remove(&key);
    }
}

/// `new` written under `key`, changing the document only if the value differs,
/// and then keeping the old value's decor.
// @A value written only where it changed with what surrounds it kept,IMPL_WRITER_KEEP,impl,[CREQ_WRITER_KEEPS_UNREAD]
fn set_value(table: &mut dyn TableLike, key: &str, new: Value) {
    match table.get_mut(key) {
        Some(Item::Value(old)) if same(old, &new) => {}
        Some(Item::Value(old)) => {
            let decor = old.decor().clone();
            *old = new;
            *old.decor_mut() = decor;
        }
        _ => {
            table.insert(key, Item::Value(new));
        }
    }
}

/// Whether two values hold the same string, boolean or whole number, or the same
/// array or inline table of those, however each is written.
fn same(written: &Value, new: &Value) -> bool {
    match (written, new) {
        (Value::String(written), Value::String(new)) => written.value() == new.value(),
        (Value::Boolean(written), Value::Boolean(new)) => written.value() == new.value(),
        // @An unchanged number left as it is written,IMPL_WRITER_SAME_NUMBER,impl,[CREQ_WRITER_WRITES_MOST, CREQ_WRITER_WRITES_ROUNDS],[DEC_DOCUMENT_KEEPS_ITS_ORDER]
        (Value::Integer(written), Value::Integer(new)) => written.value() == new.value(),
        (Value::Array(written), Value::Array(new)) => {
            written.len() == new.len()
                && written
                    .iter()
                    .zip(new.iter())
                    .all(|(written, new)| same(written, new))
        }
        (Value::InlineTable(written), Value::InlineTable(new)) => {
            written.len() == new.len()
                && written
                    .iter()
                    .all(|(key, value)| new.get(key).is_some_and(|new| same(value, new)))
        }
        _ => false,
    }
}

/// A new instance, as a table of its own: an inline table in an inline table of
/// instances, and under its own header after the others otherwise.
// @A new instance appended as a table,TRACE_WRITER_NEW_INSTANCE,trace,[],[DEC_DOCUMENT_KEEPS_ITS_ORDER]
fn new_instance(instance: &NodeInstance) -> Item {
    let mut table = Table::new();
    table.insert(
        "node_type",
        Item::Value(Value::from(instance.node_type.as_str())),
    );
    if !instance.calls.is_empty() {
        table.insert("calls", Item::Value(Value::Array(array(&instance.calls))));
    }
    if !instance.uses.is_empty() {
        table.insert("uses", Item::Value(Value::Array(array(&instance.uses))));
    }
    if !instance.bindings.is_empty() {
        table.insert(
            "bindings",
            Item::Value(Value::InlineTable(inline(&instance.bindings))),
        );
    }
    if !instance.branches.is_empty() {
        table.insert(
            "branches",
            Item::Value(Value::InlineTable(branch_table(&instance.branches))),
        );
    }
    if let Some(failed) = &instance.failed {
        table.insert("failed", Item::Value(Value::from(failed.as_str())));
    }
    if let Some(label) = &instance.label {
        table.insert("label", Item::Value(Value::from(label.as_str())));
    }
    if let Some(default) = &instance.default {
        table.insert("default", Item::Value(Value::from(default.as_str())));
    }
    if !instance.after.is_empty() {
        table.insert("after", Item::Value(Value::Array(orders(&instance.after))));
    }
    Item::Table(table)
}

fn array(calls: &[String]) -> Array {
    calls.iter().map(String::as_str).collect()
}

fn inline(bindings: &[Binding]) -> InlineTable {
    let mut table = InlineTable::new();
    for binding in bindings {
        table.insert(&binding.parameter, bound(binding));
    }
    table
}

/// A table written only through the tables under it, so that adding the first
/// instance to a document with none writes `[instances.<name>]` rather than an
/// empty `[instances]` above it.
fn implicit_table() -> Table {
    let mut table = Table::new();
    table.set_implicit(true);
    table
}

/// The document's text as it now stands: with CRLF throughout when the text read
/// held a CRLF anywhere, and LF otherwise.
// @Line endings written as they were read,IMPL_WRITER_LINE_ENDINGS,impl,[CREQ_WRITER_KEEPS_UNREAD]
impl fmt::Display for WorkflowDocument {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = self.toml.to_string();
        if self.crlf {
            f.write_str(&text.replace("\r\n", "\n").replace('\n', "\r\n"))
        } else {
            f.write_str(&text)
        }
    }
}

/// A definition refused because a workflow document cannot express it, with
/// every reason why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnwritableDefinition {
    shapes: Vec<UnwritableShape>,
}

impl UnwritableDefinition {
    /// Every shape the definition holds that a document cannot express.
    pub fn shapes(&self) -> &[UnwritableShape] {
        &self.shapes
    }
}

/// One shape the in-memory model can hold and a workflow document cannot.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum UnwritableShape {
    /// Two or more instances share one name.
    RepeatedInstance {
        /// The name they share.
        instance: String,
    },
    /// One instance binds one parameter more than once.
    RepeatedBinding {
        /// The instance binding it.
        instance: String,
        /// The parameter bound more than once.
        parameter: String,
    },
    /// A binding naming several sources is taken part by part, where a document
    /// writes `either` without `each`.
    BesideAlternatives {
        /// The instance binding it.
        instance: String,
        /// The parameter it fills.
        parameter: String,
    },
    /// A binding says what a failed part is without taking its source part by part, where a
    /// document writes `failed` only beside `each`.
    FailedWithoutEach {
        /// The instance binding it.
        instance: String,
        /// The parameter it fills.
        parameter: String,
    },
    /// A binding takes a list in rounds without taking it part by part, or with a number of rounds
    /// the reader refuses, where a document writes `rounds` from 1 up beside `each`.
    RoundsUnfit {
        /// The instance binding it.
        instance: String,
        /// The parameter it fills.
        parameter: String,
    },
    /// A binding names the most parts of a list without taking it part by part, beside rounds, or
    /// as a number the reader refuses, where a document writes `most` from 1 up beside `each`.
    MostUnfit {
        /// The instance binding it.
        instance: String,
        /// The parameter it fills.
        parameter: String,
    },
    /// A binding names endings its list goes on at without taking it part by part, or one twice,
    /// where a document writes `goes_on` beside `each`, each ending once.
    GoesOnUnfit {
        /// The instance binding it.
        instance: String,
        /// The parameter it fills.
        parameter: String,
    },
    /// A binding takes an instance's failure with an input, a first context, `each` or `failed`,
    /// where a document writes `failure` alone.
    BesideFailure {
        /// The instance binding it.
        instance: String,
        /// The parameter it fills.
        parameter: String,
    },
    /// A binding takes the workflow's argument and also names a source, or what goes with one
    /// alone, where a document writes `argument` in its place.
    BesideArgument {
        /// The instance binding it.
        instance: String,
        /// The parameter it fills.
        parameter: String,
    },
    /// A binding or one of its sources names an ending beside a failure, where a document writes
    /// the failure alone.
    EndingBeside {
        /// The instance binding it.
        instance: String,
        /// The parameter it fills.
        parameter: String,
    },
    /// The definition designates more than one output.
    SeveralOutputs {
        /// Every instance it designates, in its order.
        designated: Vec<String>,
    },
    /// An output designated beside the endings named in its place, where a document holds one.
    EndingsBesideOutput,
    /// More than one instance is named to supply one global.
    RepeatedGlobal {
        /// The global's context type.
        global: String,
    },
    /// An ending of the workflow passes on an ending and ends on a router's branch, where a
    /// document writes one of them.
    EndingBesideBranch {
        /// The workflow's ending.
        ending: String,
    },
}

impl fmt::Display for UnwritableDefinition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (position, shape) in self.shapes.iter().enumerate() {
            if position > 0 {
                f.write_str("; ")?;
            }
            write!(f, "{shape}")?;
        }
        Ok(())
    }
}

impl fmt::Display for UnwritableShape {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RepeatedInstance { instance } => write!(
                f,
                "more than one instance is named '{instance}', where a document holds one"
            ),
            Self::RepeatedBinding {
                instance,
                parameter,
            } => write!(
                f,
                "'{parameter}' of '{instance}' is bound more than once, where a document binds it once"
            ),
            Self::BesideAlternatives {
                instance,
                parameter,
            } => write!(
                f,
                "'{parameter}' of '{instance}' names several sources and is taken part by part, where a document writes either without each"
            ),
            Self::FailedWithoutEach {
                instance,
                parameter,
            } => write!(
                f,
                "'{parameter}' of '{instance}' says what a failed part is without being taken part by part, where a document writes failed only beside each = true"
            ),
            Self::RoundsUnfit {
                instance,
                parameter,
            } => write!(
                f,
                "'{parameter}' of '{instance}' takes a list in rounds without being taken part by part, or in a number of rounds no document holds, where a document writes rounds from 1 up beside each = true"
            ),
            Self::MostUnfit {
                instance,
                parameter,
            } => write!(
                f,
                "'{parameter}' of '{instance}' names the most parts of a list without being taken part by part, beside rounds, or as a number no document holds, where a document writes most from 1 up beside each = true"
            ),
            Self::GoesOnUnfit {
                instance,
                parameter,
            } => write!(
                f,
                "'{parameter}' of '{instance}' names endings its list goes on at without being taken part by part, or names one twice, where a document writes goes_on beside each = true, each ending once"
            ),
            Self::BesideFailure {
                instance,
                parameter,
            } => write!(
                f,
                "'{parameter}' of '{instance}' takes a failure with something more, where a document writes failure alone"
            ),
            Self::BesideArgument {
                instance,
                parameter,
            } => write!(
                f,
                "'{parameter}' of '{instance}' takes the workflow's argument with a source or what goes with one, where a document writes argument in its place"
            ),
            Self::EndingBeside {
                instance,
                parameter,
            } => write!(
                f,
                "'{parameter}' of '{instance}' names an ending beside a failure, where a document writes the failure alone"
            ),
            Self::SeveralOutputs { designated } => write!(
                f,
                "{} outputs are designated ('{}'), where a document names one",
                designated.len(),
                designated.join("', '")
            ),
            Self::EndingsBesideOutput => write!(
                f,
                "an output is designated beside the endings named in its place, where a document holds one of them"
            ),
            Self::RepeatedGlobal { global } => write!(
                f,
                "the global '{global}' is supplied more than once, where a document names one instance for it"
            ),
            Self::EndingBesideBranch { ending } => write!(
                f,
                "the workflow's ending '{ending}' ends on a router's branch and names an ending or an input of its own beside it, where a document writes the branch and its input"
            ),
        }
    }
}

impl std::error::Error for UnwritableDefinition {}

// --- tests -------------------------------------------------------------------
// Bare functions named after their test cases.

#[cfg(test)]
use crate::WiringDefect;
#[cfg(test)]
use crate::catalogue::{TypeCatalogue, node_type_document};
#[cfg(test)]
use crate::reader::{Pools, any_written, catalogue, read_workflow};
#[cfg(test)]
use crate::wiring::validate_wiring;
#[cfg(test)]
use crate::workflow::{context_type, instance, node_type};
#[cfg(test)]
use proptest::collection::vec;
#[cfg(test)]
use proptest::prelude::*;
#[cfg(test)]
use std::collections::BTreeMap;

/// A definition as reading a written document back is compared with it: its
/// name and output, how many instances it holds, and each instance, its
/// bindings and its calls under their names rather than in order; an instance's
/// calls in the order it lists them.
#[cfg(test)]
type ByName = (
    String,
    Vec<String>,
    usize,
    BTreeMap<String, (String, BTreeMap<String, String>, Vec<String>)>,
);

#[cfg(test)]
fn by_name(definition: &WorkflowDefinition) -> ByName {
    let instances = definition
        .instances
        .iter()
        .map(|instance| {
            let bindings = instance
                .bindings
                .iter()
                .map(|binding| (binding.parameter.clone(), binding.source.clone()))
                .collect();
            (
                instance.name.clone(),
                (instance.node_type.clone(), bindings, instance.calls.clone()),
            )
        })
        .collect();
    (
        definition.name.clone(),
        definition.designated_outputs.clone(),
        definition.instances.len(),
        instances,
    )
}

/// What `document` reads back as, with `catalogue`.
#[cfg(test)]
fn read_back(document: &WorkflowDocument, catalogue: &TypeCatalogue) -> WorkflowDefinition {
    let text = document.to_string();
    match read_workflow(document.document(), &text, catalogue) {
        Ok((definition, _)) => definition,
        Err(fault) => panic!("what was written does not read: {fault}\n{text}"),
    }
}

/// One change to a definition, drawn by index so that it applies to whatever
/// the definition holds when it comes.
#[cfg(test)]
#[derive(Clone, Debug)]
enum Change {
    Add(usize, usize, usize),
    Remove(usize),
    Rename(usize, usize),
    Bind(usize, usize, usize),
    Repoint(usize, usize, usize),
    Unbind(usize, usize),
    Output(usize),
    NoOutput,
    Name(usize),
}

#[cfg(test)]
fn any_change() -> impl Strategy<Value = Change> {
    prop_oneof![
        (any::<usize>(), any::<usize>(), any::<usize>()).prop_map(|(a, b, c)| Change::Add(a, b, c)),
        any::<usize>().prop_map(Change::Remove),
        (any::<usize>(), any::<usize>()).prop_map(|(a, b)| Change::Rename(a, b)),
        (any::<usize>(), any::<usize>(), any::<usize>())
            .prop_map(|(a, b, c)| Change::Bind(a, b, c)),
        (any::<usize>(), any::<usize>(), any::<usize>())
            .prop_map(|(a, b, c)| Change::Repoint(a, b, c)),
        (any::<usize>(), any::<usize>()).prop_map(|(a, b)| Change::Unbind(a, b)),
        any::<usize>().prop_map(Change::Output),
        Just(Change::NoOutput),
        any::<usize>().prop_map(Change::Name),
    ]
}

/// `change` applied to `definition`, keeping it a definition a document can
/// hold: a new name is always one no instance has, and a parameter is bound
/// only where it is not already. Names wired to may be no instance at all.
#[cfg(test)]
fn apply(definition: &mut WorkflowDefinition, change: &Change) {
    const FRESH: [&str; 5] = ["n1", "n2", "new one", "a", "fetch"];
    const PARAMETERS: [&str; 3] = ["input", "hint", "extra"];

    let names: Vec<String> = definition
        .instances
        .iter()
        .map(|instance| instance.name.clone())
        .collect();
    let wired_to = |pick: usize| {
        names
            .get(pick % (names.len() + 1))
            .cloned()
            .unwrap_or_else(|| "elsewhere".to_owned())
    };
    let fresh = |pick: usize| {
        (0..FRESH.len())
            .map(|offset| FRESH[(pick + offset) % FRESH.len()])
            .find(|name| names.iter().all(|taken| taken != name))
            .map(str::to_owned)
    };
    let count = definition.instances.len();

    match *change {
        Change::Add(name, declared, wire) => {
            if let Some(name) = fresh(name) {
                let mut added = instance(&name, ["source", "sink", "ghost"][declared % 3], &[]);
                if wire % 2 == 0 {
                    added.bindings.push(Binding {
                        parameter: "input".to_owned(),
                        source: wired_to(wire / 2),
                        input: None,
                        first: None,
                        otherwise: None,
                        each: false,
                        failed: None,
                        failure: false,
                        alternatives: Vec::new(),
                        label: None,
                        rounds: None,
                        argument: false,
                        most: None,
                        goes_on: Vec::new(),
                        ending: None,
                    });
                }
                definition.instances.insert(wire % (count + 1), added);
            }
        }
        Change::Remove(at) if count > 0 => {
            definition.instances.remove(at % count);
        }
        Change::Rename(at, name) if count > 0 => {
            if let Some(name) = fresh(name) {
                definition.instances[at % count].name = name;
            }
        }
        Change::Bind(at, parameter, source) if count > 0 => {
            let parameter = PARAMETERS[parameter % PARAMETERS.len()];
            let bound = &mut definition.instances[at % count].bindings;
            if bound.iter().all(|binding| binding.parameter != parameter) {
                bound.push(Binding {
                    parameter: parameter.to_owned(),
                    source: wired_to(source),
                    input: None,
                    first: None,
                    otherwise: None,
                    each: false,
                    failed: None,
                    failure: false,
                    alternatives: Vec::new(),
                    label: None,
                    rounds: None,
                    argument: false,
                    most: None,
                    goes_on: Vec::new(),
                    ending: None,
                });
            }
        }
        Change::Repoint(at, binding, source) if count > 0 => {
            let bound = &mut definition.instances[at % count].bindings;
            if !bound.is_empty() {
                let binding = binding % bound.len();
                bound[binding].source = wired_to(source);
            }
        }
        Change::Unbind(at, binding) if count > 0 => {
            let bound = &mut definition.instances[at % count].bindings;
            if !bound.is_empty() {
                let binding = binding % bound.len();
                bound.remove(binding);
            }
        }
        Change::Output(output) => definition.designated_outputs = vec![wired_to(output)],
        Change::NoOutput => definition.designated_outputs.clear(),
        Change::Name(name) => definition.name = format!("renamed {}", name % 3),
        _ => {}
    }
}

/// Names the documents changed here draw from, some of which resolve to
/// nothing.
#[cfg(test)]
const WRITTEN: Pools = Pools {
    types: &["source", "sink", "ghost"],
    parameters: &["input", "hint"],
    strangers: &["elsewhere"],
};

#[cfg(test)]
proptest! {
    /// For any document the test writes, in any of the forms TOML allows, and
    /// any sequence of changes to the definition read from it, writing the
    /// changed definition into the document and reading it back gives the
    /// changed name, instances, bindings and output.
    ///
    /// The changes add, remove and rename whole instances, which are the edits
    /// that write or delete a table rather than a value.
    #[test]
    fn every_change_reads_back(
        written in any_written(WRITTEN),
        changes in vec(any_change(), 1..=6),
    ) {
        let catalogue = catalogue();
        let text = written.text();
        let Ok((mut definition, mut document)) = read_workflow("changed.toml", &text, &catalogue) else {
            return Err(TestCaseError::fail(format!("the document written does not read:\n{text}")));
        };
        for change in &changes {
            apply(&mut definition, change);
        }

        prop_assert_eq!(write_workflow(&mut document, &definition), Ok(()));
        prop_assert_eq!(by_name(&read_back(&document, &catalogue)), by_name(&definition));
    }
}

#[test]
fn removals_leave_nothing_behind() {
    let text = "\
name = \"pipeline\"
output = \"summarise\"   # the result

# fetches the diff
[instances.fetch]
node_type = \"source\"
position = [0, 0]

[instances.summarise]
node_type = \"sink\"

[instances.summarise.bindings]
input = \"fetch\"
hint = \"fetch\"   # a second opinion

[instances.publish]
node_type = \"sink\"
bindings = { input = \"summarise\" }
";
    let catalogue = catalogue();
    let (mut definition, mut document) =
        read_workflow("pipeline.toml", text, &catalogue).expect("it reads");

    // An instance removed, a binding removed, the output removed, and an
    // instance renamed.
    definition
        .instances
        .retain(|instance| instance.name != "fetch");
    for instance in &mut definition.instances {
        instance
            .bindings
            .retain(|binding| binding.parameter != "hint");
        if instance.name == "publish" {
            instance.name = "announce".to_owned();
        }
    }
    definition.designated_outputs.clear();

    write_workflow(&mut document, &definition).expect("it writes");
    assert_eq!(
        by_name(&read_back(&document, &catalogue)),
        by_name(&definition)
    );

    // And no trace of any of them in the text: not the removed instance's
    // table, the key the model does not name on it or the comment above it, not
    // the removed binding or its comment, not the output, and not the old name.
    let written = document.to_string();
    for trace in [
        "[instances.fetch]",
        "position",
        "# fetches the diff",
        "hint",
        "# a second opinion",
        "output",
        "# the result",
        "publish",
    ] {
        assert!(!written.contains(trace), "{trace:?} is left in:\n{written}");
    }
}

#[test]
fn unchanged_document_is_byte_identical() {
    // Comments, keys the model does not name, blank lines, uneven spacing,
    // strings quoted as literals, and instances written three ways.
    let text = "\
# a workflow, annotated by hand
name    = 'review'   # a literal string, spaced out
output = \"summarise\"
version = 3
instances.fetch.node_type = 'source'
instances.fetch.colour = 'blue'


[editor]
zoom   = 2   # the editor's own

# the summariser
[instances.summarise]
node_type = \"sink\"   # declared elsewhere
position = [ 10, 20 ]

[instances.summarise.bindings]
input = 'fetch'   # wired by hand
hint= \"fetch\"

[instances.publish]
node_type = 'sink'
folded = false
bindings = {input='summarise'}
";

    // Once with the line endings every editor on Windows writes.
    for text in [text.to_owned(), text.replace('\n', "\r\n")] {
        let (definition, mut document) =
            read_workflow("review.toml", &text, &catalogue()).expect("it reads");
        write_workflow(&mut document, &definition).expect("it writes");
        assert_eq!(document.to_string(), text);
    }
}

/// A document a person and an editor have both annotated: comments above and
/// after, keys the model does not name on the document and on every instance.
/// Instance `i` binds `p0`, `p1`, ... to the names in `sources[i].0`, inline
/// or under a header of its own as `sources[i].1` says; `changed` puts one
/// binding's new source in place of its old one, and nothing else.
#[cfg(test)]
fn annotated(sources: &[(Vec<String>, bool)], changed: Option<(usize, usize, &str)>) -> String {
    let mut text = "\
# annotated by hand
name = \"w\"   # the workflow's own name
version = 2

[editor]
zoom = 2   # the editor's own
"
    .to_owned();

    for (at, (wired, inline)) in sources.iter().enumerate() {
        text += &format!(
            "\n# about i{at}\n[instances.i{at}]\nnode_type = \"sink\"   # declared elsewhere\nposition = [{at}, {at}]\n"
        );
        let wired: Vec<(String, &str)> = wired
            .iter()
            .enumerate()
            .map(|(binding, source)| {
                let source = match changed {
                    Some((instance, changed, new)) if (instance, changed) == (at, binding) => new,
                    _ => source.as_str(),
                };
                (format!("p{binding}"), source)
            })
            .collect();
        if *inline {
            let pairs: Vec<String> = wired
                .iter()
                .map(|(parameter, source)| format!("{parameter} = \"{source}\""))
                .collect();
            text += &format!("bindings = {{ {} }}   # wired inline\n", pairs.join(", "));
        } else {
            text += &format!("\n[instances.i{at}.bindings]\n");
            for (parameter, source) in &wired {
                text += &format!("{parameter} = \"{source}\"   # wired by hand\n");
            }
        }
    }
    text
}

#[cfg(test)]
proptest! {
    /// For any annotated document, repointing any one binding and writing the
    /// definition back changes that binding's value and nothing else in the
    /// text. The binding that changes is under a header of its own, with a
    /// comment after its value, on an instance carrying keys of its own.
    #[test]
    fn unread_keys_survive_a_change(
        shapes in vec((vec(0..5usize, 1..=3), any::<bool>()), 1..=4),
        target in any::<usize>(),
        binding in any::<usize>(),
        pick in any::<usize>(),
    ) {
        let names: Vec<String> = (0..shapes.len())
            .map(|at| format!("i{at}"))
            .chain(["elsewhere".to_owned()])
            .collect();
        let mut sources: Vec<(Vec<String>, bool)> = shapes
            .iter()
            .map(|(wired, inline)| {
                (wired.iter().map(|&pick| names[pick % names.len()].clone()).collect(), *inline)
            })
            .collect();

        let target = target % sources.len();
        sources[target].1 = false;
        let binding = binding % sources[target].0.len();
        let old = sources[target].0[binding].clone();
        let candidates: Vec<&String> = names.iter().filter(|name| **name != old).collect();
        let new = candidates[pick % candidates.len()].clone();

        let original = annotated(&sources, None);
        let expected = annotated(&sources, Some((target, binding, &new)));

        let catalogue = catalogue();
        let Ok((mut definition, mut document)) = read_workflow("annotated.toml", &original, &catalogue) else {
            return Err(TestCaseError::fail(format!("the document written does not read:\n{original}")));
        };
        definition.instances[target].bindings[binding].source = new;

        prop_assert_eq!(write_workflow(&mut document, &definition), Ok(()));
        prop_assert_eq!(document.to_string(), expected);
    }
}

#[test]
fn unwritable_shapes_all_named() {
    let text = "\
name = \"w\"

[instances.a]
node_type = \"source\"

[instances.b]
node_type = \"sink\"
bindings = { input = \"a\" }
";
    let (mut definition, mut document) =
        read_workflow("w.toml", text, &catalogue()).expect("it reads");
    let before = document.to_string();

    // Every shape at once, and a change made before them.
    definition.name = "renamed".to_owned();
    definition.instances.push(instance("a", "sink", &[]));
    definition.instances[1].bindings.push(Binding {
        parameter: "input".to_owned(),
        source: "b".to_owned(),
        input: None,
        first: None,
        otherwise: None,
        each: false,
        failed: None,
        failure: false,
        alternatives: Vec::new(),
        label: None,
        rounds: None,
        argument: false,
        most: None,
        goes_on: Vec::new(),
        ending: None,
    });
    definition.instances[1].bindings.push(Binding {
        parameter: "more".to_owned(),
        source: "a".to_owned(),
        input: None,
        first: Some(String::new()),
        otherwise: None,
        each: true,
        failed: None,
        failure: false,
        alternatives: vec![crate::Source {
            instance: "b".to_owned(),
            input: None,
            failure: false,
            ending: None,
        }],
        label: None,
        rounds: None,
        argument: false,
        most: None,
        goes_on: Vec::new(),
        ending: None,
    });
    definition.instances[1].bindings.push(Binding {
        parameter: "lost".to_owned(),
        source: "a".to_owned(),
        input: None,
        first: None,
        otherwise: None,
        each: false,
        failed: Some(crate::workflow::context_type("unchecked")),
        failure: false,
        alternatives: Vec::new(),
        label: None,
        rounds: None,
        argument: false,
        most: None,
        goes_on: Vec::new(),
        ending: None,
    });
    definition.instances[1].bindings.push(Binding {
        parameter: "broken".to_owned(),
        source: "a".to_owned(),
        input: Some("routed".to_owned()),
        first: None,
        otherwise: None,
        each: false,
        failed: None,
        failure: true,
        alternatives: Vec::new(),
        label: None,
        rounds: None,
        argument: false,
        most: None,
        goes_on: Vec::new(),
        ending: None,
    });
    definition.designated_outputs = vec!["a".to_owned(), "b".to_owned()];

    let refused = write_workflow(&mut document, &definition).expect_err("it is refused");
    assert_eq!(
        refused.shapes(),
        [
            UnwritableShape::RepeatedInstance {
                instance: "a".to_owned(),
            },
            UnwritableShape::RepeatedBinding {
                instance: "b".to_owned(),
                parameter: "input".to_owned(),
            },
            UnwritableShape::BesideAlternatives {
                instance: "b".to_owned(),
                parameter: "more".to_owned(),
            },
            UnwritableShape::FailedWithoutEach {
                instance: "b".to_owned(),
                parameter: "lost".to_owned(),
            },
            UnwritableShape::BesideFailure {
                instance: "b".to_owned(),
                parameter: "broken".to_owned(),
            },
            UnwritableShape::SeveralOutputs {
                designated: vec!["a".to_owned(), "b".to_owned()],
            },
        ]
    );
    assert_eq!(document.to_string(), before, "the document was edited");
}

#[test]
fn labels_written() {
    let text = "\
name = \"w\"
output = \"b\"

[instances.a]
node_type = \"source\"
label = \"STEP_A\"   # what a builds

[instances.b]
node_type = \"sink\"
bindings = { input = { from = \"a\", label = \"FLOW_A_TO_B\" }, hint = \"a\" }
";
    let catalogue = catalogue();
    let (mut definition, mut document) =
        read_workflow("w.toml", text, &catalogue).expect("it reads");
    let written = |document: &mut WorkflowDocument, definition: &WorkflowDefinition| {
        write_workflow(document, definition).expect("it writes");
        document.to_string()
    };

    // Unchanged, the text is left as it is, the labels and the comment with them; a binding
    // changed beside a labelled one leaves that one's label alone.
    assert_eq!(written(&mut document, &definition), text);
    definition.instances[1].bindings[1].source = "b".to_owned();
    let changed = written(&mut document, &definition);
    assert!(
        changed.contains(
            "bindings = { input = { from = \"a\", label = \"FLOW_A_TO_B\" }, hint = \"b\" }"
        ),
        "{changed}"
    );

    // A label changed keeps the comment beside it; a binding's label removed leaves it a name, and
    // one given a label anew is written as a table.
    definition.instances[0].label = Some("STEP_A_AGAIN".to_owned());
    definition.instances[1].bindings[0].label = None;
    definition.instances[1].bindings[1].label = Some("FLOW_B".to_owned());
    let changed = written(&mut document, &definition);
    assert!(
        changed.contains("label = \"STEP_A_AGAIN\"   # what a builds"),
        "{changed}"
    );
    assert!(
        changed
            .contains("bindings = { input = \"a\", hint = { from = \"b\", label = \"FLOW_B\" } }"),
        "{changed}"
    );

    // An instance's label removed takes its key alone; a new instance carries its own.
    definition.instances[0].label = None;
    let mut added = instance("c", "sink", &[("input", "a")]);
    added.label = Some("STEP_C".to_owned());
    added.bindings[0].label = Some("FLOW_A_TO_C".to_owned());
    definition.instances.push(added);
    let changed = written(&mut document, &definition);
    assert!(
        changed.contains("[instances.a]\nnode_type = \"source\"\n\n[instances.b]"),
        "{changed}"
    );
    assert!(
        changed.contains("[instances.c]\nnode_type = \"sink\"\nbindings = { input = { from = \"a\", label = \"FLOW_A_TO_C\" } }\nlabel = \"STEP_C\""),
        "{changed}"
    );
    assert_eq!(read_back(&document, &catalogue), definition);
}

#[test]
fn labelled_alternatives_and_failures_written() {
    let text = "name = \"w\"\noutput = \"b\"\n\n[instances.a]\nnode_type = \"source\"\n\n[instances.b]\nnode_type = \"sink\"\nbindings = { input = { either = [\"a\", \"c\"], label = \"E\" }, hint = { failure = \"a\", label = \"F\" } }\n";
    let catalogue = catalogue();
    let (mut definition, mut document) =
        read_workflow("w.toml", text, &catalogue).expect("it reads");

    // Unchanged, both are left as written; a source changed and a label changed each keep the
    // binding's label and form.
    write_workflow(&mut document, &definition).expect("it writes");
    assert_eq!(document.to_string(), text);
    definition.instances[1].bindings[0].alternatives[0].instance = "d".to_owned();
    definition.instances[1].bindings[1].label = Some("F2".to_owned());
    write_workflow(&mut document, &definition).expect("it writes");
    let written = document.to_string();
    assert!(
        written.contains("input = { either = [\"a\", \"d\"], label = \"E\" }"),
        "{written}"
    );
    assert!(
        written.contains("hint = { failure = \"a\", label = \"F2\" }"),
        "{written}"
    );
    assert_eq!(read_back(&document, &catalogue), definition);
}

#[test]
fn default_written() {
    let text = "name = \"w\"\n\n[instances.ask]\nnode_type = \"sink\"\ndefault = \"stop\"   # as before\nbranches = { stop = [], again = [\"ask\"] }\n";
    let catalogue = catalogue();
    let (mut definition, mut document) =
        read_workflow("w.toml", text, &catalogue).expect("it reads");
    write_workflow(&mut document, &definition).expect("it writes");
    assert_eq!(document.to_string(), text);

    // Changed, it keeps its comment; removed, it takes its key alone; a new instance carries one.
    definition.instances[0].default = Some("again".to_owned());
    write_workflow(&mut document, &definition).expect("it writes");
    let written = document.to_string();
    assert!(
        written.contains("default = \"again\"   # as before"),
        "{written}"
    );
    definition.instances[0].default = None;
    let mut added = instance("other", "sink", &[]);
    added.default = Some("stop".to_owned());
    definition.instances.push(added);
    write_workflow(&mut document, &definition).expect("it writes");
    let written = document.to_string();
    assert!(
        written.contains("[instances.ask]\nnode_type = \"sink\"\nbranches = "),
        "{written}"
    );
    assert!(
        written.contains("[instances.other]\nnode_type = \"sink\"\ndefault = \"stop\""),
        "{written}"
    );
    assert_eq!(read_back(&document, &catalogue), definition);
}

#[test]
fn after_written() {
    let text = "name = \"w\"\n\n[instances.repro]\nnode_type = \"sink\"\nafter = [ \"baseline\", { label = \"L\", from = \"loop\" } ]   # as drawn\n";
    let catalogue = catalogue();
    let (mut definition, mut document) =
        read_workflow("w.toml", text, &catalogue).expect("it reads");
    write_workflow(&mut document, &definition).expect("it writes");
    assert_eq!(document.to_string(), text);

    // Changed, the list is written whole and keeps its comment, a labelled order as a table.
    definition.instances[0].after[1].instance = "each".to_owned();
    write_workflow(&mut document, &definition).expect("it writes");
    let written = document.to_string();
    assert!(
        written.contains("after = [\"baseline\", { from = \"each\", label = \"L\" }]   # as drawn"),
        "{written}"
    );

    // Removed, the key goes alone; a new instance carries its own.
    definition.instances[0].after.clear();
    let added = instance("other", "sink", &[]).coming_after(&["repro"]);
    definition.instances.push(added);
    write_workflow(&mut document, &definition).expect("it writes");
    let written = document.to_string();
    assert!(
        written.contains("[instances.repro]\nnode_type = \"sink\"\n\n[instances.other]"),
        "{written}"
    );
    assert!(
        written.contains("[instances.other]\nnode_type = \"sink\"\nafter = [\"repro\"]"),
        "{written}"
    );
    assert_eq!(read_back(&document, &catalogue), definition);
}

#[test]
fn rounds_written() {
    let text = "name = \"w\"\n\n[instances.look]\nnode_type = \"sink\"\nbindings = { input = { from = \"list\", each = true, rounds = 3 } }\n";
    let catalogue = catalogue();
    let (mut definition, mut document) =
        read_workflow("w.toml", text, &catalogue).expect("it reads");
    write_workflow(&mut document, &definition).expect("it writes");
    assert_eq!(document.to_string(), text);

    // Changed, it is written beside each; removed, the binding stays taken part by part.
    definition.instances[0].bindings[0].rounds = Some(5);
    write_workflow(&mut document, &definition).expect("it writes");
    assert!(
        document
            .to_string()
            .contains("input = { from = \"list\", each = true, rounds = 5 }"),
        "{document}"
    );
    assert_eq!(read_back(&document, &catalogue), definition);
    definition.instances[0].bindings[0].rounds = None;
    write_workflow(&mut document, &definition).expect("it writes");
    assert!(
        document
            .to_string()
            .contains("input = { from = \"list\", each = true }"),
        "{document}"
    );

    // No round, more than a document holds, or rounds without each, is not written, the document
    // left as it was.
    let before = document.to_string();
    let shape = UnwritableShape::RoundsUnfit {
        instance: "look".to_owned(),
        parameter: "input".to_owned(),
    };
    for (rounds, each) in [(0, true), (u64::MAX, true), (2, false)] {
        definition.instances[0].bindings[0].rounds = Some(rounds);
        definition.instances[0].bindings[0].each = each;
        let refused = write_workflow(&mut document, &definition).expect_err("it is refused");
        assert_eq!(refused.shapes(), std::slice::from_ref(&shape), "{rounds}");
        assert_eq!(document.to_string(), before);
    }
    assert_eq!(
        shape.to_string(),
        "'input' of 'look' takes a list in rounds without being taken part by part, or in a number of rounds no document holds, where a document writes rounds from 1 up beside each = true"
    );
}

#[test]
fn endings_written() {
    // A table of its own, with a comment, is written back byte for byte.
    let text = "name = \"w\"\n\n[endings]   # the ways out\ndone = \"b\"\nearly = { from = \"a\", label = \"MARK_EARLY\" }\n\n[instances.a]\nnode_type = \"source\"\n\n[instances.b]\nnode_type = \"sink\"\nbindings = { input = \"a\" }\n";
    let catalogue = catalogue();
    let (mut definition, mut document) =
        read_workflow("w.toml", text, &catalogue).expect("it reads");
    write_workflow(&mut document, &definition).expect("it writes");
    assert_eq!(document.to_string(), text);

    // One taken out and the labelled one renamed: written anew with its label, and read back as
    // the definition.
    definition.endings.remove(0);
    definition.endings[0].name = "stopped".to_owned();
    write_workflow(&mut document, &definition).expect("it writes");
    assert!(
        document
            .to_string()
            .contains("endings = { stopped = { from = \"a\", label = \"MARK_EARLY\" } }"),
        "{document}"
    );
    assert_eq!(read_back(&document, &catalogue), definition);

    // None left, and an output in their place: the key goes and `output` is written.
    definition.endings.clear();
    definition.designated_outputs = vec!["b".to_owned()];
    write_workflow(&mut document, &definition).expect("it writes");
    assert!(!document.to_string().contains("endings"), "{document}");
    assert_eq!(read_back(&document, &catalogue), definition);

    // An output beside endings is refused, the document left as it was.
    let before = document.to_string();
    definition.endings = vec![Ending {
        name: "done".to_owned(),
        instance: "b".to_owned(),
        ending: None,
        branch: None,
        input: None,
        label: None,
    }];
    let refused = write_workflow(&mut document, &definition).expect_err("it is refused");
    assert_eq!(refused.shapes(), [UnwritableShape::EndingsBesideOutput]);
    assert_eq!(document.to_string(), before);
    assert_eq!(
        UnwritableShape::EndingsBesideOutput.to_string(),
        "an output is designated beside the endings named in its place, where a document holds one of them"
    );
}

#[test]
fn globals_written() {
    // A table of its own, with a comment, is written back byte for byte.
    let text = "name = \"w\"\noutput = \"b\"\n\n[globals]   # read by many\npolicy = \"a\"   # as it was\nbrief = 'b'\n\n[instances.a]\nnode_type = \"source\"\n\n[instances.b]\nnode_type = \"sink\"\nbindings = { input = \"a\" }\n";
    let catalogue = catalogue();
    let (mut definition, mut document) =
        read_workflow("w.toml", text, &catalogue).expect("it reads");
    write_workflow(&mut document, &definition).expect("it writes");
    assert_eq!(document.to_string(), text);

    // One supplied by another instance, one gone and one added: what is kept keeps its place and
    // its comment.
    definition.globals[0].instance = "b".to_owned();
    definition.globals[1].context_type = context_type("rules");
    write_workflow(&mut document, &definition).expect("it writes");
    assert!(
        document
            .to_string()
            .contains("[globals]   # read by many\npolicy = \"b\"   # as it was\nrules = \"b\"\n"),
        "{document}"
    );
    assert_eq!(read_back(&document, &catalogue), definition);

    // None left, the key goes; one again, it is written anew and read back. A table written with
    // none in it stays.
    let none = text.replace(
        "policy = \"a\"   # as it was\nbrief = 'b'\n",
        "# none yet\n",
    );
    let (empty, mut kept) = read_workflow("w.toml", &none, &catalogue).expect("it reads");
    write_workflow(&mut kept, &empty).expect("it writes");
    assert_eq!(kept.to_string(), none);
    assert!(none.contains("[globals]   # read by many\n# none yet\n"));
    let supplied = definition.globals.split_off(1);
    definition.globals.clear();
    write_workflow(&mut document, &definition).expect("it writes");
    assert!(!document.to_string().contains("globals"), "{document}");
    assert_eq!(read_back(&document, &catalogue), definition);
    definition.globals = supplied;
    write_workflow(&mut document, &definition).expect("it writes");
    assert_eq!(read_back(&document, &catalogue), definition);

    // Inline and as dotted keys, one changed and one added are read back as the definition.
    for written in ["globals = { policy = 'a' }", "globals.policy = 'a'"] {
        let text = text.replace("output = \"b\"\n", &format!("output = \"b\"\n{written}\n"));
        let text = text.replace(
            "[globals]   # read by many\npolicy = \"a\"   # as it was\nbrief = 'b'\n",
            "",
        );
        let (mut other, mut document) =
            read_workflow("w.toml", &text, &catalogue).expect("it reads");
        assert_eq!(other.globals.len(), 1, "{text}");
        other.globals[0].instance = "b".to_owned();
        other.globals.push(definition.globals[0].clone());
        write_workflow(&mut document, &other).expect("it writes");
        assert_eq!(read_back(&document, &catalogue), other, "{document}");
    }

    // One supplied three times is refused, named once, the document left as it was.
    let before = document.to_string();
    definition.globals = vec![definition.globals[0].clone(); 3];
    let refused = write_workflow(&mut document, &definition).expect_err("it is refused");
    assert_eq!(
        refused.to_string(),
        "the global 'rules' is supplied more than once, where a document names one instance for it"
    );
    assert_eq!(refused.shapes().len(), 1);
    assert_eq!(document.to_string(), before);
}

#[test]
fn node_endings_written() {
    // A binding, an alternative and a workflow ending each naming an ending: written back byte
    // for byte, then changed, each written anew and read back as the definition.
    let text = "name = \"w\"\nendings = { fine = \"b\", broken = { from = \"a\", ending = \"fail\" } }\n\n[instances.a]\nnode_type = \"source\"\n\n[instances.b]\nnode_type = \"sink\"\nbindings = { input = { from = \"a\", ending = \"pass\" } }\n\n[instances.c]\nnode_type = \"sink\"\nbindings = { input = { either = [{ from = \"a\", ending = \"fail\" }, \"b\"] } }\n";
    let catalogue = catalogue();
    let (mut definition, mut document) =
        read_workflow("w.toml", text, &catalogue).expect("it reads");
    write_workflow(&mut document, &definition).expect("it writes");
    assert_eq!(document.to_string(), text);

    definition.instances[1].bindings[0].ending = Some("ok".to_owned());
    definition.instances[2].bindings[0].ending = Some("bad".to_owned());
    definition.endings[1].ending = Some("bad".to_owned());
    write_workflow(&mut document, &definition).expect("it writes");
    let written = document.to_string();
    for expected in [
        "input = { from = \"a\", ending = \"ok\" }",
        "either = [{ from = \"a\", ending = \"bad\" }, \"b\"]",
        "broken = { from = \"a\", ending = \"bad\" }",
    ] {
        assert!(written.contains(expected), "{expected} in {written}");
    }
    assert_eq!(read_back(&document, &catalogue), definition);

    // Taken out, the binding is written as the name alone.
    definition.instances[1].bindings[0].ending = None;
    write_workflow(&mut document, &definition).expect("it writes");
    assert!(
        document
            .to_string()
            .contains("bindings = { input = \"a\" }"),
        "{document}"
    );

    // An ending beside an input, a binding's and an alternative's, written and read back.
    let mut inputs = definition.clone();
    inputs.instances[1].bindings[0].ending = Some("ok".to_owned());
    inputs.instances[1].bindings[0].input = Some("x".to_owned());
    inputs.instances[2].bindings[0].input = Some("y".to_owned());
    write_workflow(&mut document, &inputs).expect("it writes");
    let written = document.to_string();
    for expected in [
        "input = { from = \"a\", input = \"x\", ending = \"ok\" }",
        "either = [{ from = \"a\", input = \"y\", ending = \"bad\" }, \"b\"]",
    ] {
        assert!(written.contains(expected), "{expected} in {written}");
    }
    assert_eq!(read_back(&document, &catalogue), inputs);

    // An alternative's beside a failure: refused, the document left as it was.
    let before = document.to_string();
    let mut beside = definition.clone();
    beside.instances[2].bindings[0].alternatives[0].failure = true;
    beside.instances[2].bindings[0].alternatives[0].ending = Some("ok".to_owned());
    let refused = write_workflow(&mut document, &beside).expect_err("it is refused");
    assert_eq!(
        refused.to_string(),
        "'input' of 'c' names an ending beside a failure, where a document writes the failure alone"
    );
    assert_eq!(document.to_string(), before);
}

#[test]
fn sections_kept_by_the_writer() {
    let text = "name = \"w\"\noutput = \"b\"\n\n[sections.plan]\ntitle = \"2 · Plan\"   # the phase\nlabel = \"PART_PLAN\"\n\n[instances.a]\nnode_type = \"source\"\nsection = \"plan\"\n\n[instances.b]\nnode_type = \"sink\"\nsection = \"plan\"\nbindings = { input = \"a\" }\n\n[instances.c]\nnode_type = \"source\"\nsection = \"plan\"\n";
    let catalogue = catalogue();
    let (mut definition, mut document) =
        read_workflow("w.toml", text, &catalogue).expect("it reads");

    // A binding changed and an instance removed: the sections and every instance's section kept,
    // comment and all, but the removed instance's, which goes with it.
    definition.instances[1].bindings[0].source = "c".to_owned();
    definition.instances.remove(0);
    write_workflow(&mut document, &definition).expect("it writes");
    let written = document.to_string();
    assert!(
        written.contains(
            "[sections.plan]\ntitle = \"2 · Plan\"   # the phase\nlabel = \"PART_PLAN\"\n"
        ),
        "{written}"
    );
    assert!(!written.contains("[instances.a]"), "{written}");
    let sections = crate::read_sections("w.toml", &written).expect("it reads");
    assert_eq!(
        sections.placed,
        [
            ("b".to_owned(), "plan".to_owned()),
            ("c".to_owned(), "plan".to_owned())
        ]
    );
    assert_eq!(read_back(&document, &catalogue), definition);
}

#[test]
fn routed_input_written() {
    let catalogue = TypeCatalogue::gather(vec![node_type_document(
        "types.toml",
        vec![
            node_type("route", &[("draft", "note")], "note").routing(),
            node_type("sink", &[("input", "note")], "note"),
            node_type("source", &[], "note"),
        ],
    )])
    .expect("three distinct types gather");
    let text = "\
name = \"w\"
output = \"b\"

[instances.r]
node_type = \"route\"

[instances.b]
node_type = \"sink\"
bindings = { input = { from = \"r\", input = \"draft\" } }   # the draft, sent on

[instances.s]
node_type = \"source\"
";
    let (mut definition, mut document) =
        read_workflow("w.toml", text, &catalogue).expect("it reads");

    // Written back unchanged, the table is left as it is, comment and all.
    write_workflow(&mut document, &definition).expect("it writes");
    assert_eq!(document.to_string(), text);

    // A new instance taking the router's input, and the old one repointed to
    // the output of `s`: each written as the definition holds it, and read
    // back.
    definition
        .instances
        .push(instance("c", "sink", &[]).taking("input", "r", "draft"));
    definition.instances[1].bindings[0].source = "s".to_owned();
    definition.instances[1].bindings[0].input = None;
    write_workflow(&mut document, &definition).expect("it writes");
    let written = document.to_string();
    assert!(
        written.contains("bindings = { input = \"s\" }"),
        "{written}"
    );
    assert!(
        written.contains("bindings = { input = { from = \"r\", input = \"draft\" } }"),
        "{written}"
    );
    assert_eq!(read_back(&document, &catalogue), definition);
}

#[test]
fn first_written() {
    let catalogue = TypeCatalogue::gather(vec![node_type_document(
        "types.toml",
        vec![
            node_type("route", &[("draft", "note")], "note").routing(),
            node_type("sink", &[("input", "note"), ("hint", "note")], "note"),
        ],
    )])
    .expect("two distinct types gather");
    let text = "\
name = \"w\"
output = \"b\"

[instances.r]
node_type = \"route\"

[instances.b]
node_type = \"sink\"
bindings = { input = { from = \"r\", input = \"draft\", first = { text = '' } }, hint = \"r\" }   # starts empty
";
    let (mut definition, mut document) =
        read_workflow("w.toml", text, &catalogue).expect("it reads");

    // Written back unchanged, the binding is left as written, quotes and
    // comment and all.
    write_workflow(&mut document, &definition).expect("it writes");
    assert_eq!(document.to_string(), text);

    // The router's input loses its first context, and the output gains one
    // with a line break in it: each written as the definition holds it, and
    // read back.
    definition.instances[1].bindings[0].first = None;
    definition.instances[1] = definition.instances[1]
        .clone()
        .first("hint", "goal 1\npass 1");
    write_workflow(&mut document, &definition).expect("it writes");
    let written = document.to_string();
    assert!(
        written.contains("input = { from = \"r\", input = \"draft\" }"),
        "{written}"
    );
    assert!(
        written
            .contains("hint = { from = \"r\", first = { text = \"\"\"\ngoal 1\npass 1\"\"\" } }"),
        "{written}"
    );
    assert_eq!(read_back(&document, &catalogue), definition);
}

#[test]
fn otherwise_written() {
    let catalogue = TypeCatalogue::gather(vec![node_type_document(
        "types.toml",
        vec![
            node_type("source", &[], "note"),
            node_type("sink", &[("input", "note"), ("hint", "note")], "note"),
        ],
    )])
    .expect("two distinct types gather");
    let text = "\
name = \"w\"
output = \"b\"

[instances.a]
node_type = \"source\"

[instances.b]
node_type = \"sink\"
bindings = { input = \"a\", hint = { from = \"a\", otherwise = { text = '' } } }   # mostly none
";
    let (mut definition, mut document) =
        read_workflow("w.toml", text, &catalogue).expect("it reads");
    write_workflow(&mut document, &definition).expect("it writes");
    assert_eq!(document.to_string(), text, "written back unchanged");

    // Declared on a plain binding, after a first context, and beside several sources; and dropped.
    let sources = [("a", None), ("b", None)];
    definition.instances[1] = instance("b", "sink", &[("input", "a")])
        .otherwise("input", "none")
        .first("input", "go")
        .either("hint", &sources)
        .otherwise("hint", "neither");
    write_workflow(&mut document, &definition).expect("it writes");
    let written = document.to_string();
    assert!(
        written.contains(
            "{ from = \"a\", first = { text = \"go\" }, otherwise = { text = \"none\" } }"
        ),
        "{written}"
    );
    assert!(
        written.contains("{ either = [\"a\", \"b\"], otherwise = { text = \"neither\" } }"),
        "{written}"
    );
    assert_eq!(read_back(&document, &catalogue), definition);
    definition.instances[1] = instance("b", "sink", &[("input", "a"), ("hint", "a")]);
    write_workflow(&mut document, &definition).expect("it writes");
    assert!(!document.to_string().contains("otherwise"), "{document}");

    // Beside a failure taken alone, no document holds it.
    definition.instances[1] = instance("b", "sink", &[("input", "a")])
        .taking_failures("hint", &[("a", true)])
        .otherwise("hint", "none");
    let refused = write_workflow(&mut document, &definition).expect_err("refused");
    assert_eq!(
        refused.shapes(),
        [UnwritableShape::BesideFailure {
            instance: "b".to_owned(),
            parameter: "hint".to_owned(),
        }]
    );
}

#[test]
fn each_written() {
    let catalogue = TypeCatalogue::gather(vec![node_type_document(
        "types.toml",
        vec![
            node_type("sink", &[("input", "note")], "note"),
            node_type("source", &[], "note"),
        ],
    )])
    .expect("two distinct types gather");
    let text = "\
name = \"w\"
output = \"b\"

[instances.s]
node_type = \"source\"

[instances.b]
node_type = \"sink\"
bindings = { input = { from = 's', each = true } }   # one at a time
";
    let (mut definition, mut document) =
        read_workflow("w.toml", text, &catalogue).expect("it reads");
    assert!(definition.instances[1].bindings[0].each);

    // Written back unchanged, the binding is left as written, quotes and
    // comment and all.
    write_workflow(&mut document, &definition).expect("it writes");
    assert_eq!(document.to_string(), text);

    // The binding no longer taken part by part goes back to the name alone,
    // and a new one taking its parts is written as a table: each read back.
    definition.instances[1].bindings[0].each = false;
    definition
        .instances
        .push(instance("c", "sink", &[("input", "s")]).each("input"));
    write_workflow(&mut document, &definition).expect("it writes");
    let written = document.to_string();
    assert!(
        written.contains("bindings = { input = \"s\" }"),
        "{written}"
    );
    assert!(
        written.contains("bindings = { input = { from = \"s\", each = true } }"),
        "{written}"
    );
    assert_eq!(read_back(&document, &catalogue), definition);
}

#[test]
fn either_written() {
    let catalogue = TypeCatalogue::gather(vec![node_type_document(
        "types.toml",
        vec![
            node_type("sink", &[("input", "note")], "note"),
            node_type("source", &[], "note"),
            node_type("route", &[("draft", "note")], "note").routing(),
        ],
    )])
    .expect("three distinct types gather");
    let text = "\
name = \"w\"
output = \"j\"

[instances.s]
node_type = \"source\"

[instances.r]
node_type = \"route\"
bindings = { draft = \"s\" }
branches = { yes = [\"y\"], no = [\"j\"] }

[instances.y]
node_type = \"sink\"
bindings = { input = { from = \"r\", input = \"draft\" } }

[instances.j]
node_type = \"sink\"
bindings = { input = { either = ['y', { from = 'r', input = 'draft' }] } }   # whichever ran
";
    let (mut definition, mut document) =
        read_workflow("w.toml", text, &catalogue).expect("it reads");
    assert_eq!(definition.instances[3].bindings[0].alternatives.len(), 1);

    // Written back unchanged, the binding is left as written, quotes and
    // comment and all.
    write_workflow(&mut document, &definition).expect("it writes");
    assert_eq!(document.to_string(), text);

    // A source changed, and a new binding naming two: each written whole as
    // `either`, comment kept, the router's input as a table, and read back.
    definition.instances[3].bindings[0].alternatives[0] = crate::Source {
        instance: "s".to_owned(),
        input: None,
        failure: false,
        ending: None,
    };
    definition
        .instances
        .push(instance("k", "sink", &[]).either("input", &[("r", Some("draft")), ("y", None)]));
    write_workflow(&mut document, &definition).expect("it writes");
    let written = document.to_string();
    assert!(
        written.contains("bindings = { input = { either = [\"y\", \"s\"] } }   # whichever ran"),
        "{written}"
    );
    assert!(
        written.contains(
            "bindings = { input = { either = [{ from = \"r\", input = \"draft\" }, \"y\"] } }"
        ),
        "{written}"
    );
    assert_eq!(read_back(&document, &catalogue), definition);

    // A first context declared beside the sources, written after them and read back.
    definition.instances[3] = definition.instances[3].clone().first("input", "go");
    write_workflow(&mut document, &definition).expect("it writes");
    let written = document.to_string();
    assert!(
        written.contains(
            "bindings = { input = { either = [\"y\", \"s\"], first = { text = \"go\" } } }   # whichever ran"
        ),
        "{written}"
    );
    assert_eq!(read_back(&document, &catalogue), definition);

    // Down to one source and no first context, the binding goes back to the name alone.
    definition.instances[3].bindings[0].first = None;
    definition.instances[3].bindings[0].alternatives.clear();
    write_workflow(&mut document, &definition).expect("it writes");
    let written = document.to_string();
    assert!(
        written.contains("bindings = { input = \"y\" }   # whichever ran"),
        "{written}"
    );
    assert_eq!(read_back(&document, &catalogue), definition);
}

#[test]
fn failed_written() {
    let catalogue = TypeCatalogue::gather(vec![node_type_document(
        "types.toml",
        vec![
            node_type("sink", &[("input", "note")], "note"),
            node_type("source", &[], "note"),
        ],
    )])
    .expect("two distinct types gather");
    let text = "\
name = \"w\"
output = \"j\"

[instances.s]
node_type = \"source\"

[instances.j]
node_type = \"sink\"
bindings = { input = { from = 's', each = true, failed = 'lost' } }   # each item
";
    let (mut definition, mut document) =
        read_workflow("w.toml", text, &catalogue).expect("it reads");

    // Written back unchanged, the binding is left as written, quotes and comment and all.
    write_workflow(&mut document, &definition).expect("it writes");
    assert_eq!(document.to_string(), text);

    // The type changed, and a binding gaining it: each written whole beside each, and read back.
    definition.instances[1].bindings[0].failed = Some(crate::workflow::context_type("unchecked"));
    definition.instances.push(
        instance("k", "sink", &[("input", "s")])
            .each("input")
            .failing("input", "lost"),
    );
    write_workflow(&mut document, &definition).expect("it writes");
    let written = document.to_string();
    assert!(
        written.contains(
            "bindings = { input = { from = \"s\", each = true, failed = \"unchecked\" } }   # each item"
        ),
        "{written}"
    );
    assert!(
        written.contains("bindings = { input = { from = \"s\", each = true, failed = \"lost\" } }"),
        "{written}"
    );
    assert_eq!(read_back(&document, &catalogue), definition);

    // Taken out, the binding keeps each alone.
    definition.instances[1].bindings[0].failed = None;
    write_workflow(&mut document, &definition).expect("it writes");
    let written = document.to_string();
    assert!(
        written.contains("bindings = { input = { from = \"s\", each = true } }   # each item"),
        "{written}"
    );
    assert_eq!(read_back(&document, &catalogue), definition);
}

#[test]
fn branches_written() {
    let catalogue = TypeCatalogue::gather(vec![node_type_document(
        "types.toml",
        vec![
            node_type("route", &[("draft", "note")], "note").routing(),
            node_type("sink", &[("input", "note")], "note"),
        ],
    )])
    .expect("two distinct types gather");
    let text = "\
name = \"w\"
output = \"b\"

[instances.r]
node_type = \"route\"

[instances.r.branches]   # where the draft goes
on = [\"b\"]
back = [ \"r\" ]

[instances.b]
node_type = \"sink\"
bindings = { input = \"r\" }
";
    let (mut definition, mut document) =
        read_workflow("w.toml", text, &catalogue).expect("it reads");

    // Written back unchanged, the table is left as it is, comment and spacing
    // and all.
    write_workflow(&mut document, &definition).expect("it writes");
    assert_eq!(document.to_string(), text);

    // Changed, the branches are written as the definition declares them, and
    // a new router's too; read back, they are the definition's.
    definition.instances[0] = definition.instances[0]
        .clone()
        .branching(&[("on", &["b", "c"]), ("back", &["r"])]);
    definition
        .instances
        .push(instance("q", "route", &[]).branching(&[("stop", &[])]));
    write_workflow(&mut document, &definition).expect("it writes");
    let written = document.to_string();
    assert!(
        written.contains("branches = { on = [\"b\", \"c\"], back = [\"r\"] }"),
        "{written}"
    );
    assert!(written.contains("branches = { stop = [] }"), "{written}");
    assert_eq!(read_back(&document, &catalogue), definition);

    // Declaring none removes the key.
    definition.instances[0].branches.clear();
    write_workflow(&mut document, &definition).expect("it writes");
    let written = document.to_string();
    assert_eq!(written.matches("branches").count(), 1, "{written}");
    assert_eq!(read_back(&document, &catalogue), definition);
}

#[test]
fn wiring_defects_are_written() {
    let catalogue = TypeCatalogue::gather(vec![node_type_document(
        "types.toml",
        vec![
            node_type("source", &[], "note"),
            node_type("sink", &[("input", "note")], "note"),
            node_type("differ", &[], "diff"),
        ],
    )])
    .expect("three distinct types gather");
    let text = "\
name = \"w\"
output = \"b\"

[instances.a]
node_type = \"source\"

[instances.b]
node_type = \"sink\"
bindings = { input = \"a\" }
";
    let (mut definition, mut document) =
        read_workflow("w.toml", text, &catalogue).expect("it reads");

    // An instance of an unknown type, a binding to an instance that is not
    // there, a wire whose ends disagree, a binding to a parameter its type does
    // not declare, and no output.
    definition
        .instances
        .push(instance("ghost", "not-declared", &[]));
    definition
        .instances
        .push(instance("c", "sink", &[("input", "deleted")]));
    definition.instances.push(instance("d", "differ", &[]));
    definition.instances[1].bindings[0].source = "d".to_owned();
    definition
        .instances
        .push(instance("u", "differ", &[("nonesuch", "a")]));
    definition.designated_outputs.clear();
    // The control's own control: the definition really is defective.
    assert_eq!(validate_wiring(&definition).len(), 5);

    write_workflow(&mut document, &definition).expect("a wiring defect is written");
    assert_eq!(
        by_name(&read_back(&document, &catalogue)),
        by_name(&definition)
    );

    // The output defect a document can hold instead of none: one naming no
    // instance.
    definition.designated_outputs = vec!["nowhere".to_owned()];
    assert!(
        validate_wiring(&definition)
            .iter()
            .any(|defect| matches!(defect, WiringDefect::UnresolvedOutput { .. })),
        "the definition really designates nothing that is there"
    );
    write_workflow(&mut document, &definition).expect("a wiring defect is written");
    assert_eq!(
        by_name(&read_back(&document, &catalogue)),
        by_name(&definition)
    );
}

/// One change to an instance's calls, drawn by index like [`Change`].
#[cfg(test)]
#[derive(Clone, Debug)]
enum CallChange {
    Add(usize, usize, usize),
    Remove(usize, usize),
    Reverse(usize),
    Clear(usize),
}

#[cfg(test)]
fn any_call_change() -> impl Strategy<Value = CallChange> {
    prop_oneof![
        (any::<usize>(), any::<usize>(), any::<usize>())
            .prop_map(|(a, b, c)| CallChange::Add(a, b, c)),
        (any::<usize>(), any::<usize>()).prop_map(|(a, b)| CallChange::Remove(a, b)),
        any::<usize>().prop_map(CallChange::Reverse),
        any::<usize>().prop_map(CallChange::Clear),
    ]
}

/// `change` applied to the calls of one of `definition`'s instances. A name may
/// already be listed, and may be a node type nobody declares.
#[cfg(test)]
fn apply_call(definition: &mut WorkflowDefinition, change: &CallChange) {
    const CALLED: [&str; 4] = ["source", "sink", "ghost", "two words"];
    let count = definition.instances.len();
    if count == 0 {
        return;
    }
    match *change {
        CallChange::Add(at, name, position) => {
            let calls = &mut definition.instances[at % count].calls;
            let position = position % (calls.len() + 1);
            calls.insert(position, CALLED[name % CALLED.len()].to_owned());
        }
        CallChange::Remove(at, call) => {
            let calls = &mut definition.instances[at % count].calls;
            if !calls.is_empty() {
                let call = call % calls.len();
                calls.remove(call);
            }
        }
        CallChange::Reverse(at) => definition.instances[at % count].calls.reverse(),
        CallChange::Clear(at) => definition.instances[at % count].calls.clear(),
    }
}

#[cfg(test)]
proptest! {
    /// For any document the test writes, whose instances may declare calls in
    /// any of the forms TOML allows, and any sequence of changes to those calls -
    /// added anywhere, removed, reversed, emptied - writing the changed
    /// definition into the document and reading it back gives every instance
    /// the changed calls in the changed order.
    ///
    /// And the document as it was read, written back with its calls unchanged,
    /// is the same text byte for byte: a list naming the same node types in the
    /// same order is left alone, however it is written.
    #[test]
    fn calls_read_back(
        written in any_written(WRITTEN),
        changes in vec(any_call_change(), 0..=4),
    ) {
        let catalogue = catalogue();
        let text = written.text();
        let Ok((mut definition, mut document)) = read_workflow("calls.toml", &text, &catalogue) else {
            return Err(TestCaseError::fail(format!("the document written does not read:\n{text}")));
        };

        let mut unchanged = document.clone();
        prop_assert_eq!(write_workflow(&mut unchanged, &definition), Ok(()));
        prop_assert_eq!(unchanged.to_string(), text.clone());

        for change in &changes {
            apply_call(&mut definition, change);
        }
        prop_assert_eq!(write_workflow(&mut document, &definition), Ok(()));
        let read = read_back(&document, &catalogue);
        let calls = |definition: &WorkflowDefinition| -> BTreeMap<String, Vec<String>> {
            definition
                .instances
                .iter()
                .map(|instance| (instance.name.clone(), instance.calls.clone()))
                .collect()
        };
        prop_assert_eq!(calls(&read), calls(&definition), "{}", document);
    }
}

#[cfg(test)]
#[test]
fn pass_failure_written() {
    let catalogue = TypeCatalogue::gather(vec![node_type_document(
        "types.toml",
        vec![
            node_type("sink", &[("input", "note")], "note"),
            node_type("source", &[], "note"),
        ],
    )])
    .expect("two distinct types gather");
    let text = "\
name = \"w\"
output = \"j\"

[instances.s]
node_type = \"source\"
failed = 'lost'   # its failure

[instances.j]
node_type = \"sink\"
bindings = { input = { either = ['s', { failure = 's' }] } }
";
    let (mut definition, mut document) =
        read_workflow("w.toml", text, &catalogue).expect("it reads");

    // Written back unchanged, left as written, quotes and comments and all.
    write_workflow(&mut document, &definition).expect("it writes");
    assert_eq!(document.to_string(), text);

    // The type changed, a new instance taking the failure alone: each written, and read back.
    definition.instances[0].failed = Some(crate::workflow::context_type("broken"));
    definition
        .instances
        .push(instance("m", "sink", &[]).taking_failures("input", &[("s", true)]));
    write_workflow(&mut document, &definition).expect("it writes");
    let written = document.to_string();
    assert!(written.contains("failed = \"broken\""), "{written}");
    assert!(
        written.contains("bindings = { input = { failure = \"s\" } }"),
        "{written}"
    );
    assert_eq!(read_back(&document, &catalogue), definition);

    // The failure first among alternatives, a first context declared beside them.
    let either = instance("m", "sink", &[]).taking_failures("input", &[("s", true), ("s", false)]);
    definition.instances[2] = either.first("input", "");
    write_workflow(&mut document, &definition).expect("it writes");
    let written = document.to_string();
    assert!(
        written.contains(
            "{ input = { either = [{ failure = \"s\" }, \"s\"], first = { text = \"\" } } }"
        ),
        "{written}"
    );
    assert_eq!(read_back(&document, &catalogue), definition);

    // Taken out, the key goes.
    definition.instances[0].failed = None;
    write_workflow(&mut document, &definition).expect("it writes");
    let written = document.to_string();
    assert!(!written.contains("failed"), "{written}");
    assert_eq!(read_back(&document, &catalogue), definition);
}

#[cfg(test)]
#[test]
fn order_ending_written() {
    let catalogue = TypeCatalogue::gather(vec![node_type_document(
        "types.toml",
        vec![node_type("source", &[], "note")],
    )])
    .expect("one type gathers");
    let text = "\
name = \"w\"

[instances.a]
node_type = \"source\"

[instances.b]
node_type = \"source\"
after = [ { ending = 'none', from = 'a' } ]   # where none failed
";
    let (mut definition, mut document) =
        read_workflow("w.toml", text, &catalogue).expect("it reads");

    // Written back unchanged, left as written.
    write_workflow(&mut document, &definition).expect("it writes");
    assert_eq!(document.to_string(), text);

    // Another ending, then one beside a label, then none: each written anew and read back.
    for (ending, label, written) in [
        (
            Some("failed"),
            None,
            "{ from = \"a\", ending = \"failed\" }",
        ),
        (
            Some("failed"),
            Some("L"),
            "{ from = \"a\", ending = \"failed\", label = \"L\" }",
        ),
        (None, None, "[\"a\"]"),
    ] {
        definition.instances[1].after[0].ending = ending.map(str::to_owned);
        definition.instances[1].after[0].label = label.map(str::to_owned);
        write_workflow(&mut document, &definition).expect("it writes");
        assert!(document.to_string().contains(written), "{document}");
        assert_eq!(read_back(&document, &catalogue), definition);
    }
}

#[cfg(test)]
#[test]
fn ending_branch_written() {
    let catalogue = TypeCatalogue::gather(vec![node_type_document(
        "types.toml",
        vec![node_type("ask", &[("q", "note")], "note").routing()],
    )])
    .expect("one type gathers");
    let text = "\
name = \"w\"

[endings]
stop = { input = 'q', branch = 'stop', from = 'r' }   # the way out

[instances.r]
node_type = \"ask\"
branches = { stop = [], skip = [] }
";
    let (mut definition, mut document) =
        read_workflow("w.toml", text, &catalogue).expect("it reads");

    // Written back unchanged, left as written.
    write_workflow(&mut document, &definition).expect("it writes");
    assert_eq!(document.to_string(), text);

    // On another branch with another input, labelled: written anew and read back.
    definition.endings[0].branch = Some(EndingBranch {
        branch: "skip".to_owned(),
        input: "p".to_owned(),
    });
    definition.endings[0].label = Some("L".to_owned());
    write_workflow(&mut document, &definition).expect("it writes");
    assert!(
        document
            .to_string()
            .contains("stop = { from = \"r\", branch = \"skip\", input = \"p\", label = \"L\" }"),
        "{document}"
    );
    assert_eq!(read_back(&document, &catalogue), definition);

    // Beside an ending passed on, refused, the document left as it was.
    let before = document.to_string();
    definition.endings[0].ending = Some("fail".to_owned());
    let refused = write_workflow(&mut document, &definition).expect_err("it is refused");
    assert_eq!(
        refused.to_string(),
        "the workflow's ending 'stop' ends on a router's branch and names an ending or an input of its own beside it, where a document writes the branch and its input"
    );
    assert_eq!(document.to_string(), before);
}

#[cfg(test)]
#[test]
fn ending_input_written() {
    let catalogue = catalogue();
    let text = "\
name = \"w\"

[endings]
proven = { input = 'case', ending = 'yes', from = 'a' }   # the case itself
done = \"a\"

[instances.a]
node_type = \"source\"
";
    let (mut definition, mut document) =
        read_workflow("w.toml", text, &catalogue).expect("it reads");
    write_workflow(&mut document, &definition).expect("it writes");
    assert_eq!(document.to_string(), text);

    // Another input, and one given by the other ending: written anew and read back.
    definition.endings[0].input = Some("item".to_owned());
    definition.endings[1].input = Some("x".to_owned());
    write_workflow(&mut document, &definition).expect("it writes");
    let written = document.to_string();
    for expected in [
        "proven = { from = \"a\", ending = \"yes\", input = \"item\" }",
        "done = { from = \"a\", input = \"x\" }",
    ] {
        assert!(written.contains(expected), "{expected} in {written}");
    }
    assert_eq!(read_back(&document, &catalogue), definition);

    // Beside a router's branch, which has its own: refused, the document left as it was.
    definition.endings[1].branch = Some(EndingBranch {
        branch: "stop".to_owned(),
        input: "q".to_owned(),
    });
    let refused = write_workflow(&mut document, &definition).expect_err("it is refused");
    assert_eq!(refused.shapes().len(), 1);
    assert_eq!(document.to_string(), written);
}

#[cfg(test)]
#[test]
fn goes_on_written() {
    let catalogue = TypeCatalogue::gather(vec![node_type_document(
        "types.toml",
        vec![node_type("judge", &[("item", "note")], "note")],
    )])
    .expect("one type gathers");
    let text = "\
name = \"w\"

[instances.j]
node_type = \"judge\"
bindings = { item = { goes_on = [ 'kept', 'asked' ], each = true, from = 'list' } }   # sorted
";
    let (mut definition, mut document) =
        read_workflow("w.toml", text, &catalogue).expect("it reads");

    // Written back unchanged, left as written.
    write_workflow(&mut document, &definition).expect("it writes");
    assert_eq!(document.to_string(), text);

    // One taken out, then the last: written anew each time and read back.
    for (goes_on, written) in [
        (
            vec!["asked".to_owned()],
            "{ from = \"list\", each = true, goes_on = [\"asked\"] }",
        ),
        (Vec::new(), "{ from = \"list\", each = true }"),
    ] {
        definition.instances[0].bindings[0].goes_on = goes_on;
        write_workflow(&mut document, &definition).expect("it writes");
        assert!(document.to_string().contains(written), "{document}");
        assert_eq!(read_back(&document, &catalogue), definition);
    }

    // Without each, or an ending twice: one unwritable shape, the document left as it was.
    let before = document.to_string();
    let binding = |definition: &mut WorkflowDefinition, each: bool, goes_on: &[&str]| {
        let binding = &mut definition.instances[0].bindings[0];
        binding.each = each;
        binding.goes_on = goes_on.iter().map(|&ending| ending.to_owned()).collect();
    };
    for (each, goes_on) in [(false, &["kept"][..]), (true, &["kept", "kept"][..])] {
        binding(&mut definition, each, goes_on);
        let refused = write_workflow(&mut document, &definition).expect_err("it is refused");
        assert_eq!(
            refused.to_string(),
            "'item' of 'j' names endings its list goes on at without being taken part by part, or names one twice, where a document writes goes_on beside each = true, each ending once"
        );
        assert_eq!(document.to_string(), before);
    }
}

#[cfg(test)]
#[test]
fn most_written() {
    let catalogue = TypeCatalogue::gather(vec![node_type_document(
        "types.toml",
        vec![node_type("file", &[("item", "note")], "note")],
    )])
    .expect("one type gathers");
    let text = "\
name = \"w\"

[instances.f]
node_type = \"file\"
bindings = { item = { most = 3, each = true, from = 'list' } }   # the best three
";
    let (mut definition, mut document) =
        read_workflow("w.toml", text, &catalogue).expect("it reads");
    write_workflow(&mut document, &definition).expect("it writes");
    assert_eq!(document.to_string(), text);
    // So is a binding holding rounds, whose number is the only one beside it.
    let rounds = text.replace("most = 3", "rounds = 3");
    let (taken, mut back) = read_workflow("w.toml", &rounds, &catalogue).expect("it reads");
    write_workflow(&mut back, &taken).expect("it writes");
    assert_eq!(back.to_string(), rounds);

    for (most, written) in [
        (Some(5), "{ from = \"list\", each = true, most = 5 }"),
        (None, "{ from = \"list\", each = true }"),
    ] {
        definition.instances[0].bindings[0].most = most;
        write_workflow(&mut document, &definition).expect("it writes");
        assert!(document.to_string().contains(written), "{document}");
        assert_eq!(read_back(&document, &catalogue), definition);
    }

    // What no document holds is refused, the document left as it was: 0, past the largest whole
    // number, without each and beside rounds.
    let before = document.to_string();
    for (most, each, rounds) in [
        (0, true, None),
        (u64::MAX, true, None),
        (3, false, None),
        (3, true, Some(2)),
    ] {
        let binding = &mut definition.instances[0].bindings[0];
        (binding.most, binding.each, binding.rounds) = (Some(most), each, rounds);
        let refused = write_workflow(&mut document, &definition).expect_err("it is refused");
        assert_eq!(
            refused.to_string(),
            "'item' of 'f' names the most parts of a list without being taken part by part, beside rounds, or as a number no document holds, where a document writes most from 1 up beside each = true"
        );
        assert_eq!(document.to_string(), before);
    }
}

#[cfg(test)]
#[test]
fn uses_written() {
    let text = "name = \"w\"\noutput = \"b\"\n\n[instances.a]\nnode_type = \"source\"\nuses = [ 'sink',\n  \"lookup\" ]   # what a runs\ncalls = [\"sink\"]\n\n[instances.b]\nnode_type = \"sink\"\nbindings = { input = \"a\" }\n";
    let catalogue = catalogue();
    let (mut definition, mut document) =
        read_workflow("w.toml", text, &catalogue).expect("it reads");
    let mut written = |definition: &WorkflowDefinition| {
        write_workflow(&mut document, definition).expect("it writes");
        document.to_string()
    };
    assert_eq!(written(&definition), text, "unchanged, left as it is");

    definition.instances[0].uses = vec!["lookup".to_owned()];
    let changed = written(&definition);
    assert!(
        changed.contains("uses = [\"lookup\"]   # what a runs\ncalls = [\"sink\"]\n"),
        "{changed}"
    );

    // None left takes the key alone; a new instance carries its own.
    definition.instances[0].uses.clear();
    let mut added = definition.instances[1].clone();
    added.name = "c".to_owned();
    added.uses = vec!["sink".to_owned(), "lookup".to_owned()];
    definition.instances.push(added);
    let changed = written(&definition);
    assert_eq!(changed.matches("uses").count(), 1, "{changed}");
    let (read, _) = read_workflow("w.toml", &changed, &catalogue).expect("it reads again");
    assert_eq!(read, definition);
}

#[cfg(test)]
#[test]
fn argument_written() {
    let text = "name = \"w\"\noutput = \"b\"\n\n[instances.a]\nnode_type = \"sink\"\nbindings = { input = { each=true, argument = true } }   # its list\n\n[instances.b]\nnode_type = \"sink\"\nbindings = { input = \"a\" }\n";
    let catalogue = catalogue();
    let (mut definition, mut document) =
        read_workflow("w.toml", text, &catalogue).expect("it reads");
    let mut written = |definition: &WorkflowDefinition| {
        write_workflow(&mut document, definition).map(|()| document.to_string())
    };
    assert_eq!(
        written(&definition).as_deref(),
        Ok(text),
        "unchanged, left as it is"
    );

    // One bound since, one no longer bound, and one new: each reads back as it is held.
    let taking = definition.instances[0].bindings.remove(0);
    let wired = definition.instances[1].bindings.remove(0);
    definition.instances[0].bindings.push(wired);
    definition.instances[1].bindings.push(taking.clone());
    let mut added = definition.instances[1].clone();
    added.name = "c".to_owned();
    added.bindings[0].each = false;
    added.bindings[0].label = Some("FLOW".to_owned());
    let mut bare = added.clone();
    bare.name = "d".to_owned();
    bare.bindings[0].label = None;
    definition.instances.extend([added, bare]);
    let changed = written(&definition).expect("it writes");
    assert!(
        changed.contains("bindings = { input = { argument = true, each = true } }"),
        "{changed}"
    );
    let (read, _) = read_workflow("w.toml", &changed, &catalogue).expect("it reads again");
    assert_eq!(read, definition);

    // With a source, or what goes with one alone, a document has no place for it.
    let beside = [
        Binding {
            source: "a".to_owned(),
            ..taking.clone()
        },
        Binding {
            first: Some("go".to_owned()),
            ..taking.clone()
        },
        Binding {
            otherwise: Some("go".to_owned()),
            ..taking.clone()
        },
        Binding {
            rounds: Some(2),
            ..taking
        },
    ];
    for binding in beside {
        definition.instances[1].bindings = vec![binding];
        let refused = written(&definition).expect_err("refused");
        assert_eq!(
            refused.to_string(),
            "'input' of 'b' takes the workflow's argument with a source or what goes with one, where a document writes argument in its place"
        );
    }
}
