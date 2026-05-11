use crate::configs::Profile;

const NOT_BLUR: &str = r#"
blur {
    off
}
window-rule {
    background-effect {
        blur false
        xray true
    }
}
"#;

pub fn render_niri_kdl(profile: &Profile) -> String {
    let mut final_outout = String::with_capacity(140);

    if let Some(blur) = profile.blur
        && !blur
    {
        final_outout.push_str(NOT_BLUR);
    }

    if let Some(opacity) = profile.opacity {
        final_outout.push_str(&format!("window-rule {{\n    opacity {:.1}\n}}", opacity));
    }

    final_outout
}
