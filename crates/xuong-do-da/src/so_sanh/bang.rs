//! Bảng Markdown cho DA-1.8 (`SO_SANH_GAN_DA.md`): tóm tắt mỗi cách, chỉ số theo tư thế, ô đạt P theo vùng.

use super::{tom_tat_cong, DongSoSanh, TomTat};
use crate::tu_the_chuan::TEN_17;
use std::collections::BTreeSet;
use std::fmt::Write;

fn tieu_de(ds: &[DongSoSanh], dau: &str) -> String {
    let mut s = format!("| {dau} |");
    ds.iter().for_each(|d| s += &format!(" {} |", d.ten));
    s += "\n|---|";
    ds.iter().for_each(|_| s += "---|");
    s + "\n"
}

/// Bảng tóm tắt: một dòng mỗi cách.
pub fn bang_tom_tat(ds: &[DongSoSanh]) -> String {
    let mut s = String::from(
        "| cách | xương | N đạt | P đạt | toàn cục trượt N | toàn cục trượt P | lật Σ | xuyên Σ | nếp Σ | giãn>2 Σ | bẹp<0,5 Σ | V/V0 xấu | r/r0 min | lồi max mm | lõm min mm | cạnh max | \\|V thân−1\\| | lệch T/P mm | ms/khung | chuẩn bị ms |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n",
    );
    for d in ds {
        let t = tom_tat_cong(&d.n, None);
        let tp = tom_tat_cong(&d.p, None);
        let cg = |v: &Vec<String>| if v.is_empty() { "—".to_string() } else { v.join(", ") };
        let _ = writeln!(
            s,
            "| {} | {} | {}/{} | {}/{} | {} | {} | {} | {} | {} | {} | {} | {:.4} | {:.4} | {:+.2} | {:+.2} | {:.3} | {:.5} | {:.3} | {:.3} | {:.0} |",
            d.ten, d.so_xuong, t.o_dat, t.so_o, tp.o_dat, tp.so_o, cg(&d.n.chung.truot), cg(&d.p.chung.truot), t.lat, t.xuyen, t.nep,
            t.gian2, t.bep05, t.v_xau, t.r_min, t.loi_max, t.lom_min, t.canh_max, d.n.the_tich_than, d.n.lech_trai_phai_mm, d.ms_khung,
            d.ms_chuan_bi
        );
    }
    s
}

/// Một bảng 17 tư thế × các cách, ô = `o(tóm tắt N, tóm tắt P)`.
fn bang_theo_tu_the(ds: &[DongSoSanh], tieu: &str, o: &dyn Fn(&TomTat, &TomTat) -> String) -> String {
    let mut s = format!("**{tieu}**\n\n") + &tieu_de(ds, "tư thế");
    for tt in TEN_17 {
        s += &format!("| {tt} |");
        for d in ds {
            s += &format!(" {} |", o(&tom_tat_cong(&d.n, Some(tt)), &tom_tat_cong(&d.p, Some(tt))));
        }
        s += "\n";
    }
    s + "\n"
}

/// Các bảng theo tư thế: ô đạt N/P, V/V0 xấu, r/r0 min, lật/xuyên, nếp/giãn>2/bẹp, lồi/lõm.
pub fn bang_tu_the(ds: &[DongSoSanh]) -> String {
    let mut s = bang_theo_tu_the(ds, "Ô đạt N / P (trên số ô của tư thế)", &|n, p| format!("{}/{} · {}/{}", n.o_dat, n.so_o, p.o_dat, p.so_o));
    s += &bang_theo_tu_the(ds, "V/V0 xa 1 nhất · r/r0 nhỏ nhất", &|n, _| format!("{:.3} · {:.3}", n.v_xau, n.r_min));
    s += &bang_theo_tu_the(ds, "lật · xuyên thêm · nếp mới (cộng các ô)", &|n, _| format!("{} · {} · {}", n.lat, n.xuyen, n.nep));
    s += &bang_theo_tu_the(ds, "giãn>2 · bẹp<0,5 · cạnh max", &|n, _| format!("{} · {} · {:.2}", n.gian2, n.bep05, n.canh_max));
    s += &bang_theo_tu_the(ds, "lồi max · lõm min (mm)", &|n, _| format!("{:+.1} · {:+.1}", n.loi_max, n.lom_min));
    s
}

/// Số ô trượt P theo từng chỉ số (một ô có thể trượt nhiều chỉ số).
pub fn bang_truot_p(ds: &[DongSoSanh]) -> String {
    let ten: BTreeSet<&str> = ds.iter().flat_map(|d| d.p.o.iter().flat_map(|o| o.truot.iter().map(|s| s.as_str()))).collect();
    let mut s = String::from("**Số ô trượt P theo chỉ số**\n\n") + &tieu_de(ds, "chỉ số");
    for t in ten {
        s += &format!("| {t} |");
        for d in ds {
            s += &format!(" {} |", d.p.o.iter().filter(|o| o.truot.iter().any(|x| x == t)).count());
        }
        s += "\n";
    }
    s + "\n"
}

/// Ô đạt P theo vùng khớp (tên xương), cộng mọi tư thế có vùng đó.
pub fn bang_vung(ds: &[DongSoSanh]) -> String {
    let vung: BTreeSet<&str> = ds.iter().flat_map(|d| d.p.o.iter().map(|o| o.vung.as_str())).collect();
    let mut s = String::from("**Ô đạt P theo vùng (cộng các tư thế)**\n\n") + &tieu_de(ds, "vùng");
    for v in vung {
        s += &format!("| {v} |");
        for d in ds {
            let o: Vec<_> = d.p.o.iter().filter(|o| o.vung == v).collect();
            s += &format!(" {}/{} |", o.iter().filter(|o| o.truot.is_empty()).count(), o.len());
        }
        s += "\n";
    }
    s + "\n"
}
