Feature: uor_touchpoint_class

  This repository's Prism application, in app/, built by the Prism-DevRel
  builder from its prompt set: Class a coordination point as public, members, core or withheld from what kind of point it is, who can read the place itself and whether its link to the Foundation is confirmed.

  @UTC-01 @build
  Scenario: The app never answers public when kind is person
    Given the model in app/src/UorTouchpointClass.lex.tex
    When the Lean kernel checks inv001Holds during prismpm verify
    Then no request meets breaksInv001

  @UTC-02 @build
  Scenario: The app never answers public when reach is direct
    Given the model in app/src/UorTouchpointClass.lex.tex
    When the Lean kernel checks inv002Holds during prismpm verify
    Then no request meets breaksInv002

  @UTC-03 @build
  Scenario: The app never answers public when kind is funder
    Given the model in app/src/UorTouchpointClass.lex.tex
    When the Lean kernel checks inv003Holds during prismpm verify
    Then no request meets breaksInv003

  @UTC-04 @build
  Scenario: The app never answers public when basis is guessed
    Given the model in app/src/UorTouchpointClass.lex.tex
    When the Lean kernel checks inv004Holds during prismpm verify
    Then no request meets breaksInv004

  @UTC-05 @build
  Scenario: The app never answers public when kind is internal
    Given the model in app/src/UorTouchpointClass.lex.tex
    When the Lean kernel checks inv005Holds during prismpm verify
    Then no request meets breaksInv005

  @UTC-06 @build
  Scenario: The app never answers public when reach is not world
    Given the model in app/src/UorTouchpointClass.lex.tex
    When the Lean kernel checks inv006Holds during prismpm verify
    Then no request meets breaksInv006

  @UTC-07 @build
  Scenario: The app never answers members when kind is funder
    Given the model in app/src/UorTouchpointClass.lex.tex
    When the Lean kernel checks inv007Holds during prismpm verify
    Then no request meets breaksInv007

  @UTC-08 @build
  Scenario: The app always answers withheld when kind is person
    Given the model in app/src/UorTouchpointClass.lex.tex
    When the Lean kernel checks inv008Holds during prismpm verify
    Then no request meets breaksInv008
