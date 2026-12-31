use std::sync::Arc;

use eframe::egui::{Context, FontData, FontDefinitions, FontFamily, FontId};

const INTER_REGULAR: &[u8] = include_bytes!("../../assets/fonts/Inter-Regular.ttf");
const INTER_SEMIBOLD: &[u8] = include_bytes!("../../assets/fonts/Inter-SemiBold.ttf");
const NOTO_JP: &[u8] = include_bytes!("../../assets/fonts/NotoSansJP-Regular.otf");
const NOTO_KR: &[u8] = include_bytes!("../../assets/fonts/NotoSansKR-Regular.otf");
const NOTO_SC: &[u8] = include_bytes!("../../assets/fonts/NotoSansSC-Regular.otf");
const SEMIBOLD_FAMILY: &str = "semibold";

pub fn install(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    for (name, bytes) in [
        ("inter", INTER_REGULAR),
        ("inter-semibold", INTER_SEMIBOLD),
        ("noto-jp", NOTO_JP),
        ("noto-kr", NOTO_KR),
        ("noto-sc", NOTO_SC),
    ] {
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    }
    let proportional = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let mut regular_family = vec!["inter".to_owned()];
    regular_family.extend(["noto-jp", "noto-kr", "noto-sc"].map(str::to_owned));
    regular_family.extend(proportional.iter().cloned());
    fonts
        .families
        .insert(FontFamily::Proportional, regular_family.clone());
    let mut semibold_family = vec!["inter-semibold".to_owned()];
    semibold_family.extend(regular_family);
    fonts
        .families
        .insert(FontFamily::Name(SEMIBOLD_FAMILY.into()), semibold_family);
    ctx.set_fonts(fonts);
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SEMIBOLD_FAMILY.into()))
}
