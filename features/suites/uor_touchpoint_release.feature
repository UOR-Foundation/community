Feature: uor_touchpoint_release

  This repository's Prism application, in app/, built by the Prism-DevRel
  builder from its prompt set: Release a projection (a page, a post or an answer to a reader) only when the statement's class fits the surface's audience, the projection cites its one statement, its facts are unchanged, the actor's capability grant covers the act, and a post carries the named approver's approval. The table has no field for whether the actor is a person or an agent, so both get the same answer.

  @UTR-01 @build
  Scenario: The app never answers release when class is not public and audience is public
    Given the model in app/src/UorTouchpointRelease.lex.tex
    When the Lean kernel checks inv001Holds during prismpm verify
    Then no request meets breaksInv001

  @UTR-02 @build
  Scenario: The app never answers release when class is withheld and audience is not holder
    Given the model in app/src/UorTouchpointRelease.lex.tex
    When the Lean kernel checks inv002Holds during prismpm verify
    Then no request meets breaksInv002

  @UTR-03 @build
  Scenario: The app never answers release when class is core and audience is members
    Given the model in app/src/UorTouchpointRelease.lex.tex
    When the Lean kernel checks inv003Holds during prismpm verify
    Then no request meets breaksInv003

  @UTR-04 @build
  Scenario: The app never answers release when act is post and approval is not named
    Given the model in app/src/UorTouchpointRelease.lex.tex
    When the Lean kernel checks inv004Holds during prismpm verify
    Then no request meets breaksInv004

  @UTR-05 @build
  Scenario: The app never answers release when grant is not covers
    Given the model in app/src/UorTouchpointRelease.lex.tex
    When the Lean kernel checks inv005Holds during prismpm verify
    Then no request meets breaksInv005

  @UTR-06 @build
  Scenario: The app never answers release when trace is none
    Given the model in app/src/UorTouchpointRelease.lex.tex
    When the Lean kernel checks inv006Holds during prismpm verify
    Then no request meets breaksInv006

  @UTR-07 @build
  Scenario: The app never answers release when facts is changed
    Given the model in app/src/UorTouchpointRelease.lex.tex
    When the Lean kernel checks inv007Holds during prismpm verify
    Then no request meets breaksInv007

  @UTR-08 @build
  Scenario: The app always answers refuse when facts is changed
    Given the model in app/src/UorTouchpointRelease.lex.tex
    When the Lean kernel checks inv008Holds during prismpm verify
    Then no request meets breaksInv008
