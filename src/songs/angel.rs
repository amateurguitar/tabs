use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// Angel - Sarah McLachlan
// Source: Original Studio Arrangement (1997, Surfacing, Key of Db Major -> C Major Capo 1, 3/4 Waltz)
// Lang: EN
// Status: playtest
// Tags: ballad, waltz, 90s, piano-ballad
// Tier 2: Accurate Songbook (C Major Capo 1 = Db Major, 3/4 waltz + Intro & Outro Rolling Arpeggio TAB)
pub fn new_tab() -> Tab {
    tab! {
        "77b00177-746d-4b43-811b-8affafd7ade5"
        Meta: C Major 3 _4 108
        Tracks: [
            {chord Chord [
                $duration = D_1_2
                "C" Chord ( 1: 3 5 )
                "Csus4" Chord ( 1: 4 5 )
                "Dm" Chord ( 2: 3- 5 )
                "Em" Chord ( 3: 3- 5 )
                "F" Chord ( 4: 3 5 )
                "G" Chord ( 5: 3 5 )
            ]}
            {guitar Guitar [
                Fretboard capo: 1
                $duration = D_1_2
                "C" Shape ( _ 3 2 0 1 0 )
                "Csus4" Shape ( _ 3 3 0 1 0 )
                "Dm" Shape ( _ _ 0 2 3 1 )
                "Em" Shape ( 0 2 2 0 0 0 )
                "F" Shape ( 0 2 2 1 0 0 ) +1
                "G" Shape ( 3 2 0 0 0 3 )
                $duration = _1_8
                // Signature flowing 3/4 rolling arpeggio for Intro & Outro
                "i:c" Pick [ 5 4 3 2 3 4 ] |
                "o:end" Pick [ (5 4 3 2 1 **+) ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Intro bar 4 pickup -> Verse 1
                "i:4" Word [ _** "Spend" "all" ] |

                // Verse 1 (@ 1)
                "v1:1" Word [ "your"* "time"* "wait-"* ] |
                "v1:2" Word [ "ing"** "for" "that" ] |
                "v1:3" Word [ "se-"* "cond"* "chance,"* ] |
                "v1:4" Word [ _** "for" "a" ] |
                "v1:5" Word [ "break"* "that"* "would"* ] |
                "v1:6" Word [ "make"* "it"* "o-"* ] |
                "v1:7" Word [ "kay."**+ ] |
                "v1:8" Word [ _ "There's" "al-"* "ways"* ] |
                "v1:9" Word [ "some"* "rea-"* "son"* ] |
                "v1:10" Word [ "to"* "feel"* "not"* ] |
                "v1:11" Word [ "good"* "e-"* "nough,"* ] |
                "v1:12" Word [ _** "and" "it's" ] |
                "v1:13" Word [ "hard"* "at"* "the"* ] |
                "v1:14" Word [ "end"* "of"* "the"* ] |
                "v1:15" Word [ "day."**+ ] |
                "v1:16" Word [ _** "I" "need" ] |
                "v1:17" Word [ "some"* "dis-"* "trac-"* ] |
                "v1:18" Word [ "tion," "oh," "a" "beau-" "ti-" "ful" ] |
                "v1:19" Word [ "re-"* "lease."** ] |
                "v1:20" Word [ _ "Me-" "mo-"* "ries"* ] |
                "v1:21" Word [ "seep"* "from"* "my"* ] |
                "v1:22" Word [ "veins."**+ ] |
                "v1:23" Word [ _** "Let" "me" ] |
                "v1:24" Word [ "be"* "emp-"* "ty,"* ] |
                "v1:25" Word [ "oh,"* "and"* "weight-"* ] |
                "v1:26" Word [ "less"* "and"* "may-"* ] |
                "v1:27" Word [ "be,"* "I'll" "find" "some"* ] |
                "v1:28" Word [ "peace"* "to-"* "night."* ] |

                // Verse 2 (@ 2)
                "v2:1" Word [ "So"* "tired"* "of"* ] |
                "v2:2" Word [ "the"* "straight"* "line,"* ] |
                "v2:3" Word [ "and" "ev-" "ery-" "where" "you"* ] |
                "v2:4" Word [ "turn,"** "there's"* ] |
                "v2:5" Word [ "vul-"* "tures"* "and"* ] |
                "v2:6" Word [ "thieves"* "at" "your" "back."* ] |
                "v2:7" Word [ _**+ ] |
                "v2:8" Word [ _** "The" "storm" ] |
                "v2:9" Word [ "keeps"* "on"* "twis-"* ] |
                "v2:10" Word [ "ting,"* "keep" "on" "buil-" "ding" ] |
                "v2:11" Word [ "the"* "lies"** ] |
                "v2:12" Word [ _ "that" "you"* "make"* ] |
                "v2:13" Word [ "up"* "for"* "all"* ] |
                "v2:14" Word [ "that"* "you"* "lack."* ] |
                "v2:15" Word [ _**+ ] |
                "v2:16" Word [ _** "Don't" "make" ] |
                "v2:17" Word [ "no"* "dif-"* "fe-"* ] |
                "v2:18" Word [ "rence,"* "es-"* "cape"* ] |
                "v2:19" Word [ "one"* "last"* "time."* ] |
                "v2:20" Word [ _** "It's" "ea-" ] |
                "v2:21" Word [ "si-"* "er"* "to"* ] |
                "v2:22" Word [ "be-"* "lieve"** ] |
                "v2:23" Word [ _** "in" "this" ] |
                "v2:24" Word [ "sweet"* "mad-"* "ness,"* ] |
                "v2:25" Word [ "oh,"* "this"* "glo-"* ] |
                "v2:26" Word [ "ri-"* "ous"* "sad-"* ] |
                "v2:27" Word [ "ness,"* "that" "brings" "me"* ] |
                "v2:28" Word [ "to"* "my"* "knees."* ] |

                // Chorus ("In the arms of the angel...")
                "c:1" Word [ "In"* "the"* "arms"* ] |
                "c:2" Word [ "of" "the" "an-"* "gel,"* ] |
                "c:3" Word [ "fly"* "a-"* "way"* ] |
                "c:4" Word [ "from"* "here,"** ] |
                "c:5" Word [ "from" "this" "dark,"* "cold"* ] |
                "c:6" Word [ "ho-"* "tel"* "room,"* ] |
                "c:7" Word [ "and" "the" "end-" "less-" "ness"* ] |
                "c:8" Word [ "that"* "you"* "fear."* ] |
                "c:9" Word [ "You"* "are"* "pulled"* ] |
                "c:10" Word [ "from" "the" "wreck-"* "age"* ] |
                "c:11" Word [ "of"* "your"* "si-"* ] |
                "c:12" Word [ "lent"* "re-"* "ve-"* ] |
                "c:13" Word [ "rie."* "You're" "in" "the"* ] |
                "c:14" Word [ "arms"* "of" "the" "an-"* ] |
                "c:15" Word [ "gel,"* "may" "you" "find"* ] |
                "c:16" Word [ "some"* "com-"* "fort"* ] |
                "c:17" Word [ "here."**+ ] |

                // Outro
                "o:1" Word [ "You're" "in" "the"* "arms"* ] |
                "o:2" Word [ "of" "the" "an-"* "gel,"* ] |
                "o:3" Word [ "may"* "you"* "find"* ] |
                "o:4" Word [ "some"* "com-"* "fort"* ] |
                "o:5" Word [ "here."**+ ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:c" | ]
                } {
                    chord [ "Csus4" 1 ]
                    guitar [ "Csus4" 1 ; "i:c" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:c" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:c" | ]
                    lyrics [ "i:4" | ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ]
                } {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ]
                    lyrics [ "v1:9" | @ 1 ; "v2:9" | @ 2 ]
                } {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ]
                    lyrics [ "v1:10" | @ 1 ; "v2:10" | @ 2 ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "v1:11" | @ 1 ; "v2:11" | @ 2 ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "v1:12" | @ 1 ; "v2:12" | @ 2 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:13" | @ 1 ; "v2:13" | @ 2 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:14" | @ 1 ; "v2:14" | @ 2 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:15" | @ 1 ; "v2:15" | @ 2 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:16" | @ 1 ; "v2:16" | @ 2 ]
                } {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ]
                    lyrics [ "v1:17" | @ 1 ; "v2:17" | @ 2 ]
                } {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ]
                    lyrics [ "v1:18" | @ 1 ; "v2:18" | @ 2 ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "v1:19" | @ 1 ; "v2:19" | @ 2 ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "v1:20" | @ 1 ; "v2:20" | @ 2 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:21" | @ 1 ; "v2:21" | @ 2 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:22" | @ 1 ; "v2:22" | @ 2 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:23" | @ 1 ; "v2:23" | @ 2 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:24" | @ 1 ; "v2:24" | @ 2 ]
                } {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ]
                    lyrics [ "v1:25" | @ 1 ; "v2:25" | @ 2 ]
                } {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ]
                    lyrics [ "v1:26" | @ 1 ; "v2:26" | @ 2 ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "v1:27" | @ 1 ; "v2:27" | @ 2 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:28" | @ 1 ; "v2:28" | @ 2 ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c:3" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c:4" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "c:5" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "c:6" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:7" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:8" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:9" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:10" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c:11" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c:12" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "c:13" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "c:14" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:15" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:16" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:17" | ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "o:1" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "o:2" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "o:3" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "o:4" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:c" | ]
                    lyrics [ "o:5" | ]
                } {
                    chord [ "Csus4" 1 ]
                    guitar [ "Csus4" 1 ; "i:c" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:c" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "o:end" | ]
                }
            ]}
        ]
        Form: intro verse chorus verse chorus outro
    }
}
