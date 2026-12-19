//! Vật liệu + ảnh của tệp GLB đã mở, giữ trong `ghi_chu` của nhân vật để lần xuất lại không mất màu và ảnh
//! (da, mắt, mi, mày, tóc… nằm sẵn trong thân). Cùng cách `xuat_ao`: ảnh là chuỗi, mỗi byte một ký tự U+0000..U+00FF.
use serde_json::{json, Value};
use xuong_kieu::kieu::{Anh, CheDoAlpha, MoTaVatLieu, NhanVat};

const VL: &str = "vat_lieu_tep";

fn khoa(loai: &str, i: usize) -> String {
    format!("{loai}_tep_{i}")
}

fn alpha(a: CheDoAlpha) -> Value {
    match a {
        CheDoAlpha::Duc => json!("duc"),
        CheDoAlpha::Cat(x) => json!(x),
        CheDoAlpha::Tron => json!("tron"),
    }
}

/// Gửi `vl` + `anh` theo `nv`. Danh sách vật liệu rỗng → không làm gì (xuất như cũ).
pub fn gui(nv: &mut NhanVat, vl: &[MoTaVatLieu], anh: &[Anh]) {
    if vl.is_empty() {
        return;
    }
    let ds: Vec<Value> = vl
        .iter()
        .map(|v| {
            json!([v.ten, v.loai, v.mau_goc, [v.anh_mau, v.anh_phap, v.anh_kim_nham], [v.kim_loai, v.nham, v.ban_kinh_tan_xa],
                alpha(v.alpha), v.hai_mat, v.tan_xa])
        })
        .collect();
    nv.ghi_chu.insert(VL.into(), Value::Array(ds).to_string());
    for (i, a) in anh.iter().enumerate() {
        let (byte, mime) = match a {
            Anh::Ma { byte, mime } => (byte.clone(), mime.clone()),
            Anh::Tho(t) => (xuong_anh::png::ghi_png(t).unwrap_or_default(), "image/png".into()),
        };
        nv.ghi_chu.insert(khoa("anh", i), byte.iter().map(|&b| char::from(b)).collect());
        nv.ghi_chu.insert(khoa("mime", i), mime);
    }
}

/// Vật liệu + ảnh của tệp đã `gui`; None = thân không đến từ GLB.
pub fn lay(nv: &NhanVat) -> Option<(Vec<MoTaVatLieu>, Vec<Anh>)> {
    let ds: Vec<Value> = serde_json::from_str(nv.ghi_chu.get(VL)?).ok()?;
    let so = |v: &Value| v.as_f64().unwrap_or(0.0) as f32;
    let anh_so = |v: &Value| v.as_u64().map(|x| x as u32);
    let vl = ds
        .iter()
        .map(|d| {
            let ba = |k: usize, n: usize| (0..n).map(|j| so(&d[k][j])).collect::<Vec<f32>>();
            MoTaVatLieu {
                ten: d[0].as_str().unwrap_or_default().into(),
                loai: serde_json::from_value(d[1].clone()).unwrap_or_default(),
                mau_goc: ba(2, 4).try_into().unwrap_or([1.0; 4]),
                anh_mau: anh_so(&d[3][0]),
                anh_phap: anh_so(&d[3][1]),
                anh_kim_nham: anh_so(&d[3][2]),
                kim_loai: so(&d[4][0]),
                nham: so(&d[4][1]),
                ban_kinh_tan_xa: so(&d[4][2]),
                alpha: match &d[5] {
                    Value::String(s) if s == "tron" => CheDoAlpha::Tron,
                    Value::Number(x) => CheDoAlpha::Cat(x.as_f64().unwrap_or(0.5) as f32),
                    _ => CheDoAlpha::Duc,
                },
                hai_mat: d[6].as_bool().unwrap_or(false),
                tan_xa: ba(7, 3).try_into().unwrap_or([0.0; 3]),
            }
        })
        .collect();
    let anh = (0..)
        .map_while(|i| nv.ghi_chu.get(&khoa("anh", i)).map(|c| (i, c)))
        .map(|(i, c)| Anh::Ma {
            byte: c.chars().map(|c| c as u8).collect(),
            mime: nv.ghi_chu.get(&khoa("mime", i)).cloned().unwrap_or_else(|| "image/png".into()),
        })
        .collect();
    Some((vl, anh))
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn gui_roi_lay_giu_nguyen() {
        let v = MoTaVatLieu {
            ten: "vai".into(),
            mau_goc: [0.8, 0.78, 0.75, 1.0],
            anh_mau: Some(1),
            kim_loai: 0.25,
            nham: 0.5,
            alpha: CheDoAlpha::Cat(0.4),
            hai_mat: true,
            tan_xa: [0.1, 0.2, 0.3],
            ban_kinh_tan_xa: 0.01,
            ..Default::default()
        };
        let anh = vec![Anh::Ma { byte: vec![0, 255, 7], mime: "image/png".into() }, Anh::Ma { byte: vec![1], mime: "image/jpeg".into() }];
        let mut nv = NhanVat::default();
        gui(&mut nv, &[v.clone(), MoTaVatLieu::default()], &anh);
        assert_eq!(lay(&nv), Some((vec![v, MoTaVatLieu::default()], anh)));
        assert_eq!(lay(&NhanVat::default()), None, "thân không từ GLB");
    }
}
