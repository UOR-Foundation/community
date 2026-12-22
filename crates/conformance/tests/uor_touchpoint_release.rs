//! The `uor_touchpoint_release` suite: one test per scenario in `features/suites/uor_touchpoint_release.feature`.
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
    let model = module("app/src/UorTouchpointReleaseProofs.lex.tex");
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

/// `UTR-01`: The app never answers release when class is not public and audience is public
#[test]
fn uor_touchpoint_release_utr_01() {
    pinned(
        "breaksInv001",
        "body: (((((((((((project request class) <? 4) && ((project request audience) <? 4)) && ((project request act) <? 2)) && ((project request grant) <? 3)) && ((project request approval) <? 3)) && ((project request trace) <? 2)) && ((project request facts) <? 2)) && (not ((project request class) =? (UorTouchpointRelease::uorTouchpointReleaseClassPublic)))) && ((project request audience) =? (UorTouchpointRelease::uorTouchpointReleaseAudiencePublic))) && ((UorTouchpointRelease::uorTouchpointReleaseJudge request) =? (UorTouchpointRelease::uorTouchpointReleaseAnswerRelease)))",
        "inv001Holds",
    );
}

/// `UTR-02`: The app never answers release when class is withheld and audience is not holder
#[test]
fn uor_touchpoint_release_utr_02() {
    pinned(
        "breaksInv002",
        "body: (((((((((((project request class) <? 4) && ((project request audience) <? 4)) && ((project request act) <? 2)) && ((project request grant) <? 3)) && ((project request approval) <? 3)) && ((project request trace) <? 2)) && ((project request facts) <? 2)) && ((project request class) =? (UorTouchpointRelease::uorTouchpointReleaseClassWithheld))) && (not ((project request audience) =? (UorTouchpointRelease::uorTouchpointReleaseAudienceHolder)))) && ((UorTouchpointRelease::uorTouchpointReleaseJudge request) =? (UorTouchpointRelease::uorTouchpointReleaseAnswerRelease)))",
        "inv002Holds",
    );
}

/// `UTR-03`: The app never answers release when class is core and audience is members
#[test]
fn uor_touchpoint_release_utr_03() {
    pinned(
        "breaksInv003",
        "body: (((((((((((project request class) <? 4) && ((project request audience) <? 4)) && ((project request act) <? 2)) && ((project request grant) <? 3)) && ((project request approval) <? 3)) && ((project request trace) <? 2)) && ((project request facts) <? 2)) && ((project request class) =? (UorTouchpointRelease::uorTouchpointReleaseClassCore))) && ((project request audience) =? (UorTouchpointRelease::uorTouchpointReleaseAudienceMembers))) && ((UorTouchpointRelease::uorTouchpointReleaseJudge request) =? (UorTouchpointRelease::uorTouchpointReleaseAnswerRelease)))",
        "inv003Holds",
    );
}

/// `UTR-04`: The app never answers release when act is post and approval is not named
#[test]
fn uor_touchpoint_release_utr_04() {
    pinned(
        "breaksInv004",
        "body: (((((((((((project request class) <? 4) && ((project request audience) <? 4)) && ((project request act) <? 2)) && ((project request grant) <? 3)) && ((project request approval) <? 3)) && ((project request trace) <? 2)) && ((project request facts) <? 2)) && ((project request act) =? (UorTouchpointRelease::uorTouchpointReleaseActPost))) && (not ((project request approval) =? (UorTouchpointRelease::uorTouchpointReleaseApprovalNamed)))) && ((UorTouchpointRelease::uorTouchpointReleaseJudge request) =? (UorTouchpointRelease::uorTouchpointReleaseAnswerRelease)))",
        "inv004Holds",
    );
}

/// `UTR-05`: The app never answers release when grant is not covers
#[test]
fn uor_touchpoint_release_utr_05() {
    pinned(
        "breaksInv005",
        "body: ((((((((((project request class) <? 4) && ((project request audience) <? 4)) && ((project request act) <? 2)) && ((project request grant) <? 3)) && ((project request approval) <? 3)) && ((project request trace) <? 2)) && ((project request facts) <? 2)) && (not ((project request grant) =? (UorTouchpointRelease::uorTouchpointReleaseGrantCovers)))) && ((UorTouchpointRelease::uorTouchpointReleaseJudge request) =? (UorTouchpointRelease::uorTouchpointReleaseAnswerRelease)))",
        "inv005Holds",
    );
}

/// `UTR-06`: The app never answers release when trace is none
#[test]
fn uor_touchpoint_release_utr_06() {
    pinned(
        "breaksInv006",
        "body: ((((((((((project request class) <? 4) && ((project request audience) <? 4)) && ((project request act) <? 2)) && ((project request grant) <? 3)) && ((project request approval) <? 3)) && ((project request trace) <? 2)) && ((project request facts) <? 2)) && ((project request trace) =? (UorTouchpointRelease::uorTouchpointReleaseTraceNone))) && ((UorTouchpointRelease::uorTouchpointReleaseJudge request) =? (UorTouchpointRelease::uorTouchpointReleaseAnswerRelease)))",
        "inv006Holds",
    );
}

/// `UTR-07`: The app never answers release when facts is changed
#[test]
fn uor_touchpoint_release_utr_07() {
    pinned(
        "breaksInv007",
        "body: ((((((((((project request class) <? 4) && ((project request audience) <? 4)) && ((project request act) <? 2)) && ((project request grant) <? 3)) && ((project request approval) <? 3)) && ((project request trace) <? 2)) && ((project request facts) <? 2)) && ((project request facts) =? (UorTouchpointRelease::uorTouchpointReleaseFactsChanged))) && ((UorTouchpointRelease::uorTouchpointReleaseJudge request) =? (UorTouchpointRelease::uorTouchpointReleaseAnswerRelease)))",
        "inv007Holds",
    );
}

/// `UTR-08`: The app always answers refuse when facts is changed
#[test]
fn uor_touchpoint_release_utr_08() {
    pinned(
        "breaksInv008",
        "body: ((((((((((project request class) <? 4) && ((project request audience) <? 4)) && ((project request act) <? 2)) && ((project request grant) <? 3)) && ((project request approval) <? 3)) && ((project request trace) <? 2)) && ((project request facts) <? 2)) && ((project request facts) =? (UorTouchpointRelease::uorTouchpointReleaseFactsChanged))) && (not ((UorTouchpointRelease::uorTouchpointReleaseJudge request) =? (UorTouchpointRelease::uorTouchpointReleaseAnswerRefuse))))",
        "inv008Holds",
    );
}
