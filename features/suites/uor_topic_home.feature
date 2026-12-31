Feature: uor_topic_home

  This repository's Prism application, in app/, built by the Prism-DevRel
  builder from its prompt set: Give the single home of a topic; being a function of the topic alone, it can never name two.

  @UTH-01 @build
  Scenario: The app always answers dotgithub when topic is governance
    Given the model in app/src/UorTopicHome.lex.tex
    When the Lean kernel checks inv001Holds during prismpm verify
    Then no request meets breaksInv001

  @UTH-02 @build
  Scenario: The app always answers register when topic is funding
    Given the model in app/src/UorTopicHome.lex.tex
    When the Lean kernel checks inv002Holds during prismpm verify
    Then no request meets breaksInv002

  @UTH-03 @build
  Scenario: The app never answers discord when topic is funding
    Given the model in app/src/UorTopicHome.lex.tex
    When the Lean kernel checks inv003Holds during prismpm verify
    Then no request meets breaksInv003

  @UTH-04 @build
  Scenario: The app never answers discord when topic is governance
    Given the model in app/src/UorTopicHome.lex.tex
    When the Lean kernel checks inv004Holds during prismpm verify
    Then no request meets breaksInv004

  @UTH-05 @build
  Scenario: The app always answers discord when topic is community
    Given the model in app/src/UorTopicHome.lex.tex
    When the Lean kernel checks inv005Holds during prismpm verify
    Then no request meets breaksInv005
