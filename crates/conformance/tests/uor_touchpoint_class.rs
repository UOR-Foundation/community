//! The `uor_touchpoint_class` suite: one test per scenario in `features/suites/uor_touchpoint_class.feature`.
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
    let model = module("app/src/UorTouchpointClassProofs.lex.tex");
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

/// `UTC-01`: The app never answers public when kind is person
#[test]
fn uor_touchpoint_class_utc_01() {
    pinned(
        "breaksInv001",
        "body: ((((((project request kind) <? 6) && ((project request reach) <? 4)) && ((project request basis) <? 2)) && ((project request kind) =? (UorTouchpointClass::uorTouchpointClassKindPerson))) && ((UorTouchpointClass::uorTouchpointClassJudge request) =? (UorTouchpointClass::uorTouchpointClassAnswerPublic)))",
        "inv001Holds",
    );
}

/// `UTC-02`: The app never answers public when reach is direct
#[test]
fn uor_touchpoint_class_utc_02() {
    pinned(
        "breaksInv002",
        "body: ((((((project request kind) <? 6) && ((project request reach) <? 4)) && ((project request basis) <? 2)) && ((project request reach) =? (UorTouchpointClass::uorTouchpointClassReachDirect))) && ((UorTouchpointClass::uorTouchpointClassJudge request) =? (UorTouchpointClass::uorTouchpointClassAnswerPublic)))",
        "inv002Holds",
    );
}

/// `UTC-03`: The app never answers public when kind is funder
#[test]
fn uor_touchpoint_class_utc_03() {
    pinned(
        "breaksInv003",
        "body: ((((((project request kind) <? 6) && ((project request reach) <? 4)) && ((project request basis) <? 2)) && ((project request kind) =? (UorTouchpointClass::uorTouchpointClassKindFunder))) && ((UorTouchpointClass::uorTouchpointClassJudge request) =? (UorTouchpointClass::uorTouchpointClassAnswerPublic)))",
        "inv003Holds",
    );
}

/// `UTC-04`: The app never answers public when basis is guessed
#[test]
fn uor_touchpoint_class_utc_04() {
    pinned(
        "breaksInv004",
        "body: ((((((project request kind) <? 6) && ((project request reach) <? 4)) && ((project request basis) <? 2)) && ((project request basis) =? (UorTouchpointClass::uorTouchpointClassBasisGuessed))) && ((UorTouchpointClass::uorTouchpointClassJudge request) =? (UorTouchpointClass::uorTouchpointClassAnswerPublic)))",
        "inv004Holds",
    );
}

/// `UTC-05`: The app never answers public when kind is internal
#[test]
fn uor_touchpoint_class_utc_05() {
    pinned(
        "breaksInv005",
        "body: ((((((project request kind) <? 6) && ((project request reach) <? 4)) && ((project request basis) <? 2)) && ((project request kind) =? (UorTouchpointClass::uorTouchpointClassKindInternal))) && ((UorTouchpointClass::uorTouchpointClassJudge request) =? (UorTouchpointClass::uorTouchpointClassAnswerPublic)))",
        "inv005Holds",
    );
}

/// `UTC-06`: The app never answers public when reach is not world
#[test]
fn uor_touchpoint_class_utc_06() {
    pinned(
        "breaksInv006",
        "body: ((((((project request kind) <? 6) && ((project request reach) <? 4)) && ((project request basis) <? 2)) && (not ((project request reach) =? (UorTouchpointClass::uorTouchpointClassReachWorld)))) && ((UorTouchpointClass::uorTouchpointClassJudge request) =? (UorTouchpointClass::uorTouchpointClassAnswerPublic)))",
        "inv006Holds",
    );
}

/// `UTC-07`: The app never answers members when kind is funder
#[test]
fn uor_touchpoint_class_utc_07() {
    pinned(
        "breaksInv007",
        "body: ((((((project request kind) <? 6) && ((project request reach) <? 4)) && ((project request basis) <? 2)) && ((project request kind) =? (UorTouchpointClass::uorTouchpointClassKindFunder))) && ((UorTouchpointClass::uorTouchpointClassJudge request) =? (UorTouchpointClass::uorTouchpointClassAnswerMembers)))",
        "inv007Holds",
    );
}

/// `UTC-08`: The app always answers withheld when kind is person
#[test]
fn uor_touchpoint_class_utc_08() {
    pinned(
        "breaksInv008",
        "body: ((((((project request kind) <? 6) && ((project request reach) <? 4)) && ((project request basis) <? 2)) && ((project request kind) =? (UorTouchpointClass::uorTouchpointClassKindPerson))) && (not ((UorTouchpointClass::uorTouchpointClassJudge request) =? (UorTouchpointClass::uorTouchpointClassAnswerWithheld))))",
        "inv008Holds",
    );
}
