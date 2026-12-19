//! Lệnh `xuong plugin` (liệt kê) và `xuong lenh` (chi tiết lệnh).

use std::fmt::Write;

use serde_json::{json, Value};
use xuong_loi::{Cong, KhoPlugin, Loi, MoTaLenh, Plugin};

use crate::in_ra::Ra;

fn json_plugin(p: &dyn Plugin, lenh: &[MoTaLenh]) -> Value {
    json!({ "ten": p.ten(), "mo_ta": p.mo_ta(), "lenh": lenh })
}

/// `xuong plugin`: mỗi plugin một khối — tên, mô tả, rồi các lệnh.
pub fn liet_ke(kho: &KhoPlugin) -> Ra {
    let mut chu = String::new();
    let mut ds = Vec::new();
    for p in kho.tat_ca() {
        let lenh = p.lenh();
        let _ = writeln!(chu, "{} — {}", p.ten(), p.mo_ta());
        let rong = lenh.iter().map(|l| l.ten.chars().count()).max().unwrap_or(0);
        for l in &lenh {
            let _ = writeln!(chu, "  {:rong$}  {}", l.ten, l.mo_ta);
        }
        ds.push(json_plugin(p, &lenh));
    }
    let _ = writeln!(chu, "\n{} plugin. Xem chi tiết: xuong lenh <plugin>[.<lenh>]", ds.len());
    Ra { van_ban: chu, json: Value::Array(ds) }
}

fn dong_cong(nhan: &str, ds: &[Cong], chu: &mut String) {
    if ds.is_empty() {
        let _ = writeln!(chu, "  {nhan:8} (không có)");
    }
    for (i, c) in ds.iter().enumerate() {
        let dau = if i == 0 { nhan } else { "" };
        let them = if c.tuy_chon { ", tuỳ chọn" } else { "" };
        let _ = writeln!(chu, "  {dau:8} {} ({}{them})", c.ten, c.loai);
    }
}

fn chi_tiet_mot(plugin: &str, l: &MoTaLenh, chu: &mut String) {
    let _ = writeln!(chu, "{plugin}.{} — {}", l.ten, l.mo_ta);
    dong_cong("vào:", &l.vao, chu);
    dong_cong("ra:", &l.ra, chu);
    if l.tham_so.is_empty() {
        let _ = writeln!(chu, "  {:8} (không có)", "tham số:");
    }
    for (i, (k, v)) in l.tham_so.iter().enumerate() {
        let dau = if i == 0 { "tham số:" } else { "" };
        let mac_dinh = if v.is_empty() { "(bắt buộc)".to_string() } else { format!("= {v:?}") };
        let _ = writeln!(chu, "  {dau:8} {k} {mac_dinh}");
    }
}

/// `xuong lenh <plugin>[.<lenh>]`: chi tiết một lệnh, hoặc mọi lệnh của plugin.
pub fn chi_tiet(kho: &KhoPlugin, plugin: &str, lenh: Option<&str>) -> Result<Ra, Loi> {
    let p = kho.tim(plugin)?;
    let ds = match lenh {
        Some(l) => vec![p.tim_lenh(l)?],
        None => p.lenh(),
    };
    let mut chu = String::new();
    if lenh.is_none() {
        let _ = writeln!(chu, "{} — {}\n", p.ten(), p.mo_ta());
    }
    for l in &ds {
        chi_tiet_mot(plugin, l, &mut chu);
        chu.push('\n');
    }
    let json = match lenh {
        Some(_) => json!({ "plugin": plugin, "lenh": ds[0] }),
        None => json_plugin(p, &ds),
    };
    Ok(Ra { van_ban: chu, json })
}
