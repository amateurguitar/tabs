use notation_tab::prelude::*;

pub mod songs;
pub mod classical;
pub mod beginner;

pub fn main() {
    //songs
    write_tab(&songs::imagine::new_tab(), "tabs/songs/imagine.ron");
    write_tab(&songs::knockin_on_heavens_door::new_tab(), "tabs/songs/knockin_on_heavens_door.ron");
    write_tab(&songs::scarborough_fair::new_tab(), "tabs/songs/scarborough_fair.ron");
    write_tab(&songs::vincent::new_tab(), "tabs/songs/vincent.ron");
    write_tab(&songs::wish_you_were_here::new_tab(), "tabs/songs/wish_you_were_here.ron");
    //classical
    write_tab(&classical::canon_in_d::new_tab(), "tabs/classical/canon_in_d.ron");
    //beginner
    write_tab(&beginner::right_hand_1::new_tab(), "tabs/beginner/right_hand_1.ron");
    write_tab(&beginner::right_hand_1::new_tab(), "tabs/beginner/right_hand_1.ron");
    write_tab(&beginner::g_major_3rd_string::new_tab(), "tabs/beginner/g_major_3rd_string.ron");
}
