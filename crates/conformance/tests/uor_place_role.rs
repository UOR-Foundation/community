//! The `uor_place_role` suite: one test per scenario in `features/suites/uor_place_role.feature`.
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
    let model = module("app/src/UorPlaceRoleProofs.lex.tex");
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

/// `UPR-01`: The app always answers home when named is yes
#[test]
fn uor_place_role_upr_01() {
    pinned(
        "breaksInv001",
        "body: ((((((project request named) <? 2) && ((project request feed) <? 3)) && ((project request activity) <? 3)) && ((project request named) =? (UorPlaceRole::uorPlaceRoleNamedYes))) && (not ((UorPlaceRole::uorPlaceRoleJudge request) =? (UorPlaceRole::uorPlaceRoleAnswerHome))))",
        "inv001Holds",
    );
}

/// `UPR-02`: The app never answers home when named is no
#[test]
fn uor_place_role_upr_02() {
    pinned(
        "breaksInv002",
        "body: ((((((project request named) <? 2) && ((project request feed) <? 3)) && ((project request activity) <? 3)) && ((project request named) =? (UorPlaceRole::uorPlaceRoleNamedNo))) && ((UorPlaceRole::uorPlaceRoleJudge request) =? (UorPlaceRole::uorPlaceRoleAnswerHome)))",
        "inv002Holds",
    );
}

/// `UPR-03`: The app never answers retire when activity is unknown
#[test]
fn uor_place_role_upr_03() {
    pinned(
        "breaksInv003",
        "body: ((((((project request named) <? 2) && ((project request feed) <? 3)) && ((project request activity) <? 3)) && ((project request activity) =? (UorPlaceRole::uorPlaceRoleActivityUnknown))) && ((UorPlaceRole::uorPlaceRoleJudge request) =? (UorPlaceRole::uorPlaceRoleAnswerRetire)))",
        "inv003Holds",
    );
}

/// `UPR-04`: The app never answers retire when activity is active
#[test]
fn uor_place_role_upr_04() {
    pinned(
        "breaksInv004",
        "body: ((((((project request named) <? 2) && ((project request feed) <? 3)) && ((project request activity) <? 3)) && ((project request activity) =? (UorPlaceRole::uorPlaceRoleActivityActive))) && ((UorPlaceRole::uorPlaceRoleJudge request) =? (UorPlaceRole::uorPlaceRoleAnswerRetire)))",
        "inv004Holds",
    );
}

/// `UPR-05`: The app never answers mirror when feed is not automatic
#[test]
fn uor_place_role_upr_05() {
    pinned(
        "breaksInv005",
        "body: ((((((project request named) <? 2) && ((project request feed) <? 3)) && ((project request activity) <? 3)) && (not ((project request feed) =? (UorPlaceRole::uorPlaceRoleFeedAutomatic)))) && ((UorPlaceRole::uorPlaceRoleJudge request) =? (UorPlaceRole::uorPlaceRoleAnswerMirror)))",
        "inv005Holds",
    );
}
