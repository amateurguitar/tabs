use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// Wake Me Up When September Ends - Green Day
// Source: Green Day "American Idiot" (2004) — Acoustic Studio Arrangement (Key of G, Capo 0, 4/4, 105 BPM)
// Lang: EN
// Status: playtest
// Tags: rock, acoustic, ballad, green-day
// Tier 2: Accurate Songbook (Iconic G-major 4@5 3@0 2@3 Intro/Outro Arpeggio TAB + Verse x3 + Chorus x2 + Solo)
pub fn new_tab() -> Tab {
    tab! {
        "b36b08ad-bd77-4f74-8bcc-693f67ade290"
        Meta: G Major 4 _4 105
        Tracks: [
            {chord Chord [
                $duration = _1
                "G" Chord ( 1: 3 5 )
                "G/#F" Chord ( 1: 3 5 /7 )
                "Em" Chord ( 6: 3- 5 )
                "Em/D" Chord ( 6: 3- 5 /7- )
                "C" Chord ( 4: 3 5 )
                "Cm" Chord ( 4: 3- 5 )
                "Bm" Chord ( 3: 3- 5 )
                "D" Chord ( 5: 3 5 )
                $duration = _1_2
                "G,D/#F" Chord [ ( 1: 3 5 ) ( 5: 3 5 /3 ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "G" Shape ( 3 2 0 0 3 3 )
                "G/#F" Shape ( 2 _ 0 0 3 3 )
                "Em" Shape ( 0 2 2 0 3 3 )
                "Em/D" Shape ( _ _ 0 0 3 3 )
                "C" Shape ( _ 3 2 0 1 0 )
                "Cm" Shape ( _ 0 2 2 1 0 ) +3
                "Bm" Shape ( _ 0 2 2 1 0 ) +2
                "D" Shape ( _ _ 0 2 3 2 )
                $duration = _1_2
                "G,D/#F"
                    "G;1" Shape ( 3 2 0 0 3 3 )
                    "D/#F;1" Shape ( 2 _ 0 2 3 2 ) |
                $duration = _1_8
                // Iconic studio acoustic arpeggio motif (D-string walk-down: 5 -> 4 -> 2 -> 0)
                "i:G" Pick [ 4@5 3@0 2@3 4@5 3@0 2@3 4@5 3@0 ] |
                "i:G_Fs" Pick [ 4@4 3@0 2@3 4@4 3@0 2@3 4@4 3@0 ] |
                "i:Em" Pick [ 4@2 3@0 2@3 4@2 3@0 2@3 4@2 3@0 ] |
                "i:Em_D" Pick [ 4@0 3@0 2@3 4@0 3@0 2@3 4@0 3@0 ] |
                "i:C" Pick [ 5@3 4@2 3@0 2@1 5@3 4@2 3@0 2@1 ] |
                "i:Cm" Pick [ 5@3 4@5 3@5 2@4 5@3 4@5 3@5 2@4 ] |
                "i:G_end" Pick [ 4@5 3@0 2@3 4@5 3@0 2@3 (6@3 4@0 3@0 2@3 *) ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Verse Stanza A (shared across Verse 1, 2, 3)
                "va:1" Word [ "Sum-" "mer" "has" "come" "and" "passed"*+ ] |
                "va:2" Word [ _** "The" "in-" "no-" "cent" ] |
                "va:3" Word [ "can"* "ne-" "ver" "last"** ] |
                "va:4" Word [ _*** ] |
                "va:5" Word [ "Wake"* "me" "up" "when" "Sep-" "tem-" "ber" ] |
                "va:6" Word [ "ends"*** ] |
                "va:7" Word [ _*** ] |
                "va:8" Word [ _*** ] |

                // Verse 1 Stanza B
                "v1b:1" Word [ "Like" "my" "fa-" "ther's" "come" "to" "pass"* ] |
                "v1b:2" Word [ _** "Se-" "ven" "years"* ] |
                "v1b:3" Word [ "has"* "gone" "so" "fast"** ] |
                "v1b:4" Word [ _*** ] |
                "v1b:5" Word [ "Wake"* "me" "up" "when" "Sep-" "tem-" "ber" ] |
                "v1b:6" Word [ "ends"*** ] |
                "v1b:7" Word [ _*** ] |
                "v1b:8" Word [ _*** ] |

                // Verse 2 Stanza B
                "v2b:1" Word [ "Ring"* "out" "the" "bells" "a-" "gain"* ] |
                "v2b:2" Word [ _** "Like" "we" "did"* ] |
                "v2b:3" Word [ "when"* "spring" "be-" "gan"** ] |
                "v2b:4" Word [ _*** ] |
                "v2b:5" Word [ "Wake"* "me" "up" "when" "Sep-" "tem-" "ber" ] |
                "v2b:6" Word [ "ends"*** ] |
                "v2b:7" Word [ _*** ] |
                "v2b:8" Word [ _*** ] |

                // Verse 3 Stanza B
                "v3b:1" Word [ "Like" "my" "fa-" "ther's" "come" "to" "pass"* ] |
                "v3b:2" Word [ _** "Twen-" "ty" "years"* ] |
                "v3b:3" Word [ "has"* "gone" "so" "fast"** ] |
                "v3b:4" Word [ _*** ] |
                "v3b:5" Word [ "Wake"* "me" "up" "when" "Sep-" "tem-" "ber" ] |
                "v3b:6" Word [ "ends"*** ] |
                "v3b:7" Word [ _*** ] |
                "v3b:8" Word [ _*** ] |

                // Chorus (shared across Chorus 1 & Chorus 2)
                "c:1" Word [ "Here"* "comes" "the" "rain" "a-" "gain"* ] |
                "c:2" Word [ _*** ] |
                "c:3" Word [ "Fal-" "ling" "from" "the" "stars"** ] |
                "c:4" Word [ _*** ] |
                "c:5" Word [ "Drenched"* "in" "my" "pain" "a-" "gain"* ] |
                "c:6" Word [ _*** ] |
                "c:7" Word [ "Be-" "com-" "ing" "who" "we" "are"*+ ] |
                "c:8" Word [ _*** ] |
                "c:9" Word [ "As"* "my" "me-" "mo-" "ry" "rests"* ] |
                "c:10" Word [ _ "But" "ne-" "ver" "for-" "gets" "what" "I" ] |
                "c:11" Word [ "lost"*** ] |
                "c:12" Word [ _*** ] |
                "c:13" Word [ "Wake"* "me" "up" "when" "Sep-" "tem-" "ber" ] |
                "c:14" Word [ "ends"*** ] |
                "c:15" Word [ _*** ] |
                "c:16" Word [ _*** ] |

                // Outro
                "o:1" Word [ "Wake"* "me" "up" "when" "Sep-" "tem-" "ber" ] |
                "o:2" Word [ "ends"*** ] |
                "o:3" Word [ _*** ] |
                "o:4" Word [ "Wake"* "me" "up" "when" "Sep-" "tem-" "ber" ] |
                "o:5" Word [ "ends"*** ] |
                "o:6" Word [ _*** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:G" | ]
                } {
                    chord [ "G/#F" 1 ]
                    guitar [ "G/#F" 1 ; "i:G_Fs" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ; "i:Em" | ]
                } {
                    chord [ "Em/D" 1 ]
                    guitar [ "Em/D" 1 ; "i:Em_D" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:C" | ]
                } {
                    chord [ "Cm" 1 ]
                    guitar [ "Cm" 1 ; "i:Cm" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:G" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:G" | ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "va:1" | ]
                } {
                    chord [ "G/#F" 1 ]
                    guitar [ "G/#F" 1 ]
                    lyrics [ "va:2" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "va:3" | ]
                } {
                    chord [ "Em/D" 1 ]
                    guitar [ "Em/D" 1 ]
                    lyrics [ "va:4" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "va:5" | ]
                } {
                    chord [ "Cm" 1 ]
                    guitar [ "Cm" 1 ]
                    lyrics [ "va:6" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "va:7" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "va:8" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1b:1" | @ 1 ; "v2b:1" | @ 2 ; "v3b:1" | @ 3 ]
                } {
                    chord [ "G/#F" 1 ]
                    guitar [ "G/#F" 1 ]
                    lyrics [ "v1b:2" | @ 1 ; "v2b:2" | @ 2 ; "v3b:2" | @ 3 ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v1b:3" | @ 1 ; "v2b:3" | @ 2 ; "v3b:3" | @ 3 ]
                } {
                    chord [ "Em/D" 1 ]
                    guitar [ "Em/D" 1 ]
                    lyrics [ "v1b:4" | @ 1 ; "v2b:4" | @ 2 ; "v3b:4" | @ 3 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1b:5" | @ 1 ; "v2b:5" | @ 2 ; "v3b:5" | @ 3 ]
                } {
                    chord [ "Cm" 1 ]
                    guitar [ "Cm" 1 ]
                    lyrics [ "v1b:6" | @ 1 ; "v2b:6" | @ 2 ; "v3b:6" | @ 3 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1b:7" | @ 1 ; "v2b:7" | @ 2 ; "v3b:7" | @ 3 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1b:8" | @ 1 ; "v2b:8" | @ 2 ; "v3b:8" | @ 3 ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:3" | ]
                } {
                    chord [ "G,D/#F" | ]
                    guitar [ "G,D/#F" | ]
                    lyrics [ "c:4" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c:5" | ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ]
                    lyrics [ "c:6" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:7" | ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                    lyrics [ "c:8" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:9" | ]
                } {
                    chord [ "G/#F" 1 ]
                    guitar [ "G/#F" 1 ]
                    lyrics [ "c:10" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c:11" | ]
                } {
                    chord [ "Em/D" 1 ]
                    guitar [ "Em/D" 1 ]
                    lyrics [ "c:12" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:13" | ]
                } {
                    chord [ "Cm" 1 ]
                    guitar [ "Cm" 1 ]
                    lyrics [ "c:14" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:15" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:16" | ]
                }
            ]}
            {solo Solo [
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                } {
                    chord [ "G,D/#F" | ]
                    guitar [ "G,D/#F" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:C" | ]
                    lyrics [ "o:1" | ]
                } {
                    chord [ "Cm" 1 ]
                    guitar [ "Cm" 1 ; "i:Cm" | ]
                    lyrics [ "o:2" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:G" | ]
                    lyrics [ "o:3" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:C" | ]
                    lyrics [ "o:4" | ]
                } {
                    chord [ "Cm" 1 ]
                    guitar [ "Cm" 1 ; "i:Cm" | ]
                    lyrics [ "o:5" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:G_end" | ]
                    lyrics [ "o:6" | ]
                }
            ]}
        ]
        Form: intro verse chorus verse chorus solo verse outro
    }
}
