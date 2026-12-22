//! The structure a run of a manifest would follow, as JSON: every instance, binding and branch of
//! its workflow, and under each instance invoking a workflow, that workflow's own.

use agconflo_core::{Binding, NodeInstance};
use agconflo_runner::{Project, Projects, from_folder};
use serde_json::{Value, json};

// @The structure printed from what check read,IMPL_STRUCTURE_PRINTED,impl,[CREQ_COMMAND_PRINTS_STRUCTURE, CREQ_COMMAND_PRINTS_SECTIONS, CREQ_COMMAND_PRINTS_GLOBALS],[DEC_DEFAULT_ROUTE_WHERE_NOBODY_ANSWERS, DEC_GLOBAL_NEEDS_TOLD_BY_CHECK, DEC_STRUCTURE_PRINTED_BY_CHECK, DEC_LABEL_ON_INSTANCES_AND_BINDINGS, DEC_SECTIONS_READ_APART, DEC_ORDER_WRITTEN_AS_AFTER, DEC_ROUNDS_DECLARED_ON_THE_EACH_BINDING, DEC_ENDINGS_DECLARED_BY_THE_WORKFLOW, DEC_ENDING_A_BRANCH_OF_ITS_INSTANCE]
/// The structure of the projects one manifest reaches, its workflow first: the top project named
/// as the manifest was given, each invoked one by its file from the top manifest's folder.
pub fn structure(projects: &Projects) -> Value {
    let root = projects.root();
    workflow(projects, root, root.manifest(), &mut Vec::new())
}

/// One project's workflow with its modules' files as its manifest writes them, `chain` the files
/// of the workflows invoking it; one already on the chain is named and not printed again.
fn workflow(projects: &Projects, project: &Project, named: &str, chain: &mut Vec<String>) -> Value {
    let definition = project.definition();
    if chain.iter().any(|file| file == named) {
        return json!({ "manifest": named, "workflow": definition.name, "again": true });
    }
    chain.push(named.to_owned());
    let instances: Vec<Value> = definition
        .instances
        .iter()
        .map(|instance| self::instance(projects, project, instance, chain))
        .collect();
    chain.pop();
    let sections: Vec<Value> = project
        .sections()
        .sections
        .iter()
        .map(|section| {
            json!({
                "name": section.name,
                "title": section.title,
                "within": section.within,
                "label": section.label,
            })
        })
        .collect();
    json!({
        "manifest": named,
        "workflow": definition.name,
        "output": definition.designated_outputs.first(),
        "endings": definition.endings.iter().map(|ending| json!({
            "name": ending.name,
            "instance": ending.instance,
            "ending": ending.ending,
            "branch": ending.branch.as_ref().map(|on| &on.branch),
            "input": ending.branch.as_ref().map(|on| &on.input).or(ending.input.as_ref()),
            "label": ending.label,
        })).collect::<Vec<_>>(),
        "globals": definition.globals_read().iter().map(|global| json!({
            "type": global.context_type.as_str(),
            "instance": definition.supplier_of(&global.context_type),
        })).collect::<Vec<_>>(),
        "sections": sections,
        "modules": project.modules().iter().map(|module| json!({
            "name": module.name,
            "file": module.file,
        })).collect::<Vec<_>>(),
        "instances": instances,
    })
}

/// What the manifest makes of a node type: a workflow it invokes, a tool, a person's step or
/// router, a router or a script.
fn kind(project: &Project, node_type: &str) -> &'static str {
    let routes = project
        .definition()
        .node_types
        .iter()
        .any(|declared| declared.name == node_type && declared.routes());
    if project.invoking(node_type).is_some() {
        "workflow"
    } else if project.tool(node_type).is_some() {
        "tool"
    } else if project.persons().iter().any(|person| person == node_type) {
        if routes { "person_router" } else { "person" }
    } else if routes {
        "router"
    } else {
        "script"
    }
}

/// One instance as printed, with its node type's globals and its script's file as its manifest
/// writes it; a tool's with its secrets and network, one invoking a workflow with what each
/// parameter fills and that workflow's structure.
fn instance(
    projects: &Projects,
    project: &Project,
    instance: &NodeInstance,
    chain: &mut Vec<String>,
) -> Value {
    let declared = project
        .definition()
        .node_types
        .iter()
        .find(|declared| declared.name == instance.node_type);
    let mut printed = json!({
        "name": instance.name,
        "node_type": instance.node_type,
        "kind": kind(project, &instance.node_type),
        "endings": declared.map_or(&[][..], |declared| declared.endings.as_slice()),
        "globals": declared.map_or(Vec::new(), |declared| {
            declared.globals.iter().map(|global| global.as_str()).collect()
        }),
        "script": project
            .scripts()
            .iter()
            .find(|script| script.node_type == instance.node_type)
            .map(|script| script.file.as_str()),
        "label": instance.label,
        "section": project.sections().of(&instance.name),
        "bindings": instance.bindings.iter().map(binding).collect::<Vec<_>>(),
        "branches": instance.branches.iter().map(|branch| json!({
            "name": branch.name,
            "instances": branch.instances,
        })).collect::<Vec<_>>(),
        "calls": instance.calls,
        "uses": instance.uses,
        "failed": instance.failed.as_ref().map(|failed| failed.as_str()),
        "default": instance.default,
        "after": instance.after.iter().map(|after| json!({
            "instance": after.instance,
            "ending": after.ending,
            "label": after.label,
        })).collect::<Vec<_>>(),
    });
    if let Some(tool) = project.tool(&instance.node_type) {
        printed["tool"] = json!({
            "secrets": tool.secrets,
            "network": tool.network,
            "must_succeed": tool.must_succeed,
            "list": tool.list,
        });
    }
    if let Some(invoked) = project.invoking(&instance.node_type) {
        let named = from_folder(invoked.path(), projects.folder());
        let named = named.to_string_lossy();
        printed["fills"] = invoked
            .fills()
            .iter()
            .map(|(parameter, inside, its)| {
                json!({ "parameter": parameter, "instance": inside, "its_parameter": its })
            })
            .collect();
        printed["invokes"] = workflow(projects, projects.of(invoked), &named, chain);
    }
    printed
}

fn binding(binding: &Binding) -> Value {
    json!({
        "parameter": binding.parameter,
        "argument": binding.argument,
        "sources": binding.sources().into_iter().map(|(instance, input, failure, ending)| json!({
            "instance": instance,
            "input": input,
            "failure": failure,
            "ending": ending,
        })).collect::<Vec<_>>(),
        "first": binding.first,
        "otherwise": binding.otherwise,
        "each": binding.each,
        "goes_on": binding.goes_on,
        "most": binding.most,
        "rounds": binding.rounds,
        "failed": binding.failed.as_ref().map(|failed| failed.as_str()),
        "label": binding.label,
    })
}

/// The structure of `projects` as JSON text, or why it could not be written.
pub fn printed(projects: &Projects) -> Result<String, String> {
    serde_json::to_string_pretty(&structure(projects)).map_err(|fault| fault.to_string())
}
