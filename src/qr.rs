use qrcode::render::{svg, unicode};
use qrcode::{EcLevel, QrCode};

pub fn render_svg(data: &str) -> Result<String, qrcode::types::QrError> {
    let code = QrCode::with_error_correction_level(data.as_bytes(), EcLevel::M)?;
    let svg_xml = code
        .render::<svg::Color>()
        .min_dimensions(220, 220)
        .quiet_zone(true)
        .dark_color(svg::Color("#11161F"))
        .light_color(svg::Color("#FFFFFF"))
        .build();
    let clean = match svg_xml.find("<svg") {
        Some(idx) => svg_xml[idx..].to_string(),
        None => svg_xml,
    };
    Ok(clean)
}

pub fn render_terminal(data: &str) -> Result<String, qrcode::types::QrError> {
    let code = QrCode::with_error_correction_level(data.as_bytes(), EcLevel::L)?;
    let art = code
        .render::<unicode::Dense1x2>()
        .dark_color(unicode::Dense1x2::Light)
        .light_color(unicode::Dense1x2::Dark)
        .quiet_zone(true)
        .build();
    Ok(art)
}
