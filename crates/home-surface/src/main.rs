pub mod ui;

use speedyui::{SpeedyApplication, elements::Component};

fn main() {
    // Start the periodic self-update check in the background.
    // update::spawn_update_checker();

    // let root = rect(BG).fill().padding(48.0).child(
    //     row()
    //         .fill()
    //         .align(Align::Center)
    //         .justify(Justify::SpaceBetween)
    //         .child(clock())
    //         .child(widgets()),
    // );

    // SpeedyApplication::new("Home Surface", root)
    //     .window_size((1600, 900))
    //     .multisampling(16)
    //     .run();

    let font_bytes = include_bytes!("../../../fonts/SourceSans/SourceSans3-VariableFont_wght.ttf");

    SpeedyApplication::new("Home Surface", ui::HomeScreen::default().boxed())
        .register_font("sans", font_bytes)
        .window_size((1600, 900))
        .multisampling(16)
        .run();
}
