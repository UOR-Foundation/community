Feature: uor_plan_phase

  This repository's Prism application, in app/, built by the Prism-DevRel
  builder from its prompt set: Three phases, each ended by one gate that can be checked. Phase one ends when the Organization Owner has adopted and logged the model. Phase two ends when the public view is published on Prism. Phase three ends when the community home has moved and no single server is needed.

  @UPP-01 @build
  Scenario: The app always answers one when adopted is no
    Given the model in app/src/UorPlanPhase.lex.tex
    When the Lean kernel checks inv001Holds during prismpm verify
    Then no request meets breaksInv001

  @UPP-02 @build
  Scenario: The app never answers three when published is no
    Given the model in app/src/UorPlanPhase.lex.tex
    When the Lean kernel checks inv002Holds during prismpm verify
    Then no request meets breaksInv002

  @UPP-03 @build
  Scenario: The app never answers done when published is no
    Given the model in app/src/UorPlanPhase.lex.tex
    When the Lean kernel checks inv003Holds during prismpm verify
    Then no request meets breaksInv003

  @UPP-04 @build
  Scenario: The app never answers done when home is no
    Given the model in app/src/UorPlanPhase.lex.tex
    When the Lean kernel checks inv004Holds during prismpm verify
    Then no request meets breaksInv004

  @UPP-05 @build
  Scenario: The app never answers done when holders is no
    Given the model in app/src/UorPlanPhase.lex.tex
    When the Lean kernel checks inv005Holds during prismpm verify
    Then no request meets breaksInv005

  @UPP-06 @build
  Scenario: The app never answers done when adopted is no
    Given the model in app/src/UorPlanPhase.lex.tex
    When the Lean kernel checks inv006Holds during prismpm verify
    Then no request meets breaksInv006
