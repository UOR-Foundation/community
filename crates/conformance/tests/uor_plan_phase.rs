//! The `uor_plan_phase` suite: one test per scenario in `features/suites/uor_plan_phase.feature`.
//!
//! Written by the Prism-DevRel builder from the app's prompt. The theorems are
//! checked by the Lean kernel when `just vv` runs `prismpm verify` on `app/`.
//! What these tests hold fixed is what each theorem is about, so a weakened
//! statement that still verifies fails the gate.

use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("crates/conformance is two below the root")
        .to_path_buf()
}

/// The body of the top-level declaration named `name`, up to its closing brace.
fn declaration<'a>(model: &'a str, name: &str) -> &'a str {
    let start = model
        .find(&format!("\n  name: {name},\n"))
        .unwrap_or_else(|| panic!("{name} is not declared"));
    let end = model[start..]
        .find("\n}\n")
        .unwrap_or_else(|| panic!("{name} is not closed"));
    &model[start..start + end]
}

fn module(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).expect("the module")
}

/// The condition no request may meet, and the theorem that says none does.
fn pinned(breaks: &str, condition: &str, theorem: &str) {
    let model = module("app/src/UorPlanPhaseProofs.lex.tex");
    let found = declaration(&model, breaks);
    assert!(
        found.contains(condition),
        "the condition of {breaks} changed:\n{found}"
    );
    let holds = declaration(&model, theorem);
    let statement = format!("statement: (({breaks} request) = false),");
    assert!(
        holds.contains(&statement),
        "{theorem} must state that no request meets {breaks}:\n{holds}"
    );
}

/// `UPP-01`: The app always answers one when adopted is no
#[test]
fn uor_plan_phase_upp_01() {
    pinned(
        "breaksInv001",
        "body: (((((((project request adopted) <? 2) && ((project request published) <? 2)) && ((project request home) <? 2)) && ((project request holders) <? 2)) && ((project request adopted) =? (UorPlanPhase::uorPlanPhaseAdoptedNo))) && (not ((UorPlanPhase::uorPlanPhaseJudge request) =? (UorPlanPhase::uorPlanPhaseAnswerOne))))",
        "inv001Holds",
    );
}

/// `UPP-02`: The app never answers three when published is no
#[test]
fn uor_plan_phase_upp_02() {
    pinned(
        "breaksInv002",
        "body: (((((((project request adopted) <? 2) && ((project request published) <? 2)) && ((project request home) <? 2)) && ((project request holders) <? 2)) && ((project request published) =? (UorPlanPhase::uorPlanPhasePublishedNo))) && ((UorPlanPhase::uorPlanPhaseJudge request) =? (UorPlanPhase::uorPlanPhaseAnswerThree)))",
        "inv002Holds",
    );
}

/// `UPP-03`: The app never answers done when published is no
#[test]
fn uor_plan_phase_upp_03() {
    pinned(
        "breaksInv003",
        "body: (((((((project request adopted) <? 2) && ((project request published) <? 2)) && ((project request home) <? 2)) && ((project request holders) <? 2)) && ((project request published) =? (UorPlanPhase::uorPlanPhasePublishedNo))) && ((UorPlanPhase::uorPlanPhaseJudge request) =? (UorPlanPhase::uorPlanPhaseAnswerDone)))",
        "inv003Holds",
    );
}

/// `UPP-04`: The app never answers done when home is no
#[test]
fn uor_plan_phase_upp_04() {
    pinned(
        "breaksInv004",
        "body: (((((((project request adopted) <? 2) && ((project request published) <? 2)) && ((project request home) <? 2)) && ((project request holders) <? 2)) && ((project request home) =? (UorPlanPhase::uorPlanPhaseHomeNo))) && ((UorPlanPhase::uorPlanPhaseJudge request) =? (UorPlanPhase::uorPlanPhaseAnswerDone)))",
        "inv004Holds",
    );
}

/// `UPP-05`: The app never answers done when holders is no
#[test]
fn uor_plan_phase_upp_05() {
    pinned(
        "breaksInv005",
        "body: (((((((project request adopted) <? 2) && ((project request published) <? 2)) && ((project request home) <? 2)) && ((project request holders) <? 2)) && ((project request holders) =? (UorPlanPhase::uorPlanPhaseHoldersNo))) && ((UorPlanPhase::uorPlanPhaseJudge request) =? (UorPlanPhase::uorPlanPhaseAnswerDone)))",
        "inv005Holds",
    );
}

/// `UPP-06`: The app never answers done when adopted is no
#[test]
fn uor_plan_phase_upp_06() {
    pinned(
        "breaksInv006",
        "body: (((((((project request adopted) <? 2) && ((project request published) <? 2)) && ((project request home) <? 2)) && ((project request holders) <? 2)) && ((project request adopted) =? (UorPlanPhase::uorPlanPhaseAdoptedNo))) && ((UorPlanPhase::uorPlanPhaseJudge request) =? (UorPlanPhase::uorPlanPhaseAnswerDone)))",
        "inv006Holds",
    );
}
