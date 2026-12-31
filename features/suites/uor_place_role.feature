Feature: uor_place_role

  This repository's Prism application, in app/, built by the Prism-DevRel
  builder from its prompt set: From whether the place is the topic's home, how content reaches it and its activity, say whether it is the home, a mirror, a pointer, to be retired, or must be asked about first.

  @UPR-01 @build
  Scenario: The app always answers home when named is yes
    Given the model in app/src/UorPlaceRole.lex.tex
    When the Lean kernel checks inv001Holds during prismpm verify
    Then no request meets breaksInv001

  @UPR-02 @build
  Scenario: The app never answers home when named is no
    Given the model in app/src/UorPlaceRole.lex.tex
    When the Lean kernel checks inv002Holds during prismpm verify
    Then no request meets breaksInv002

  @UPR-03 @build
  Scenario: The app never answers retire when activity is unknown
    Given the model in app/src/UorPlaceRole.lex.tex
    When the Lean kernel checks inv003Holds during prismpm verify
    Then no request meets breaksInv003

  @UPR-04 @build
  Scenario: The app never answers retire when activity is active
    Given the model in app/src/UorPlaceRole.lex.tex
    When the Lean kernel checks inv004Holds during prismpm verify
    Then no request meets breaksInv004

  @UPR-05 @build
  Scenario: The app never answers mirror when feed is not automatic
    Given the model in app/src/UorPlaceRole.lex.tex
    When the Lean kernel checks inv005Holds during prismpm verify
    Then no request meets breaksInv005
