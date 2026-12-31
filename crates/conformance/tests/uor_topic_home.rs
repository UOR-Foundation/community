//! The `uor_topic_home` suite: one test per scenario in `features/suites/uor_topic_home.feature`.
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
    let model = module("app/src/UorTopicHomeProofs.lex.tex");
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

/// `UTH-01`: The app always answers dotgithub when topic is governance
#[test]
fn uor_topic_home_uth_01() {
    pinned(
        "breaksInv001",
        "body: ((((project request topic) <? 9) && ((project request topic) =? (UorTopicHome::uorTopicHomeTopicGovernance))) && (not ((UorTopicHome::uorTopicHomeJudge request) =? (UorTopicHome::uorTopicHomeAnswerDotgithub))))",
        "inv001Holds",
    );
}

/// `UTH-02`: The app always answers register when topic is funding
#[test]
fn uor_topic_home_uth_02() {
    pinned(
        "breaksInv002",
        "body: ((((project request topic) <? 9) && ((project request topic) =? (UorTopicHome::uorTopicHomeTopicFunding))) && (not ((UorTopicHome::uorTopicHomeJudge request) =? (UorTopicHome::uorTopicHomeAnswerRegister))))",
        "inv002Holds",
    );
}

/// `UTH-03`: The app never answers discord when topic is funding
#[test]
fn uor_topic_home_uth_03() {
    pinned(
        "breaksInv003",
        "body: ((((project request topic) <? 9) && ((project request topic) =? (UorTopicHome::uorTopicHomeTopicFunding))) && ((UorTopicHome::uorTopicHomeJudge request) =? (UorTopicHome::uorTopicHomeAnswerDiscord)))",
        "inv003Holds",
    );
}

/// `UTH-04`: The app never answers discord when topic is governance
#[test]
fn uor_topic_home_uth_04() {
    pinned(
        "breaksInv004",
        "body: ((((project request topic) <? 9) && ((project request topic) =? (UorTopicHome::uorTopicHomeTopicGovernance))) && ((UorTopicHome::uorTopicHomeJudge request) =? (UorTopicHome::uorTopicHomeAnswerDiscord)))",
        "inv004Holds",
    );
}

/// `UTH-05`: The app always answers discord when topic is community
#[test]
fn uor_topic_home_uth_05() {
    pinned(
        "breaksInv005",
        "body: ((((project request topic) <? 9) && ((project request topic) =? (UorTopicHome::uorTopicHomeTopicCommunity))) && (not ((UorTopicHome::uorTopicHomeJudge request) =? (UorTopicHome::uorTopicHomeAnswerDiscord))))",
        "inv005Holds",
    );
}
