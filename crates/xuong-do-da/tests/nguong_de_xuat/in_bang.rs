//! In: bảng P /67 trước/sau (cũ, mức A, mức B), ô đổi trạng thái, ô app còn trượt, bảng chi tiết từng ô × cấu hình.
use super::bang_a::{hai_muc, BANG_A};
use super::bang_b::kiem_b;
use super::chay::KetQua;
use std::fmt::Write;
use xuong_do_da::nguong::{kiem, nguong_p_o, nhan_mm, BangP};

/// Trượt của mọi ô theo 3 mức: [cũ, A, B].
pub fn cham(k: &KetQua) -> Vec<[Vec<String>; 3]> {
    k.o.iter().map(|o| {
        let (c, a) = hai_muc(&o.tu_the, &o.vrm, &o.cs, &o.ng, k.s);
        [c, a, kiem_b(o, k.s)]
    }).collect()
}

fn dem(c: &[[Vec<String>; 3]], m: usize, chi_nam: bool, k: &KetQua) -> usize {
    c.iter().zip(&k.o).filter(|(x, o)| x[m].is_empty() && (!chi_nam || o.tu_the == "nam_tay")).count()
}

/// (tóm tắt, chi tiết).
pub fn tat_ca(ds: &[KetQua]) -> (String, String) {
    let mut s = String::from("## Mô phỏng (cùng một lần chạy, cổng P thật)\n\nBảng mức A:\n");
    for d in &BANG_A {
        let _ = writeln!(s, "- {} / {}: {}", d.tu_the, d.vung, d.mo_ta);
    }
    s += "\n| cấu hình | P cũ /67 | P mức A | P mức B | nắm tay cũ/A/B /30 | toàn cục trượt (không tính vào /67) |\n|---|---|---|---|---|---|\n";
    let ch: Vec<_> = ds.iter().map(cham).collect();
    for (k, c) in ds.iter().zip(&ch) {
        assert_eq!(k.o.iter().filter(|o| kiem(&o.cs, &nhan_mm(&nguong_p_o(BangP::Moi, &o.tu_the, &o.vrm), k.s)).is_empty()).count(), k.cong.o.iter().filter(|o| o.truot.is_empty()).count(), "{}: chấm lại ≠ cổng", k.ma);
        let _ = writeln!(s, "| {} | {} | {} | {} | {}/{}/{} | {:?} |", k.ma, dem(c, 0, false, k), dem(c, 1, false, k), dem(c, 2, false, k),
                         dem(c, 0, true, k), dem(c, 1, true, k), dem(c, 2, true, k), k.cong.chung.truot);
    }
    for (k, c) in ds.iter().zip(&ch) {
        let _ = writeln!(s, "\n### {} — ô đổi trạng thái", k.ma);
        for (m, ten) in [(1, "A"), (2, "B")] {
            for (o, x) in k.o.iter().zip(c) {
                if x[0].is_empty() != x[m].is_empty() {
                    let huong = if x[0].is_empty() { "ĐẠT→TRƯỢT" } else { "trượt→đạt" };
                    let _ = writeln!(s, "- [{ten}] {huong} {}/{} cũ {:?} → {:?}", o.tu_the, o.vrm, x[0], x[m]);
                }
            }
        }
        for (m, ten) in [(1, "A"), (2, "B")] {
            let con: Vec<String> = k.o.iter().zip(c).filter(|(_, x)| !x[m].is_empty()).map(|(o, x)| format!("{}/{} {:?}", o.tu_the, o.vrm, x[m])).collect();
            let _ = writeln!(s, "- còn trượt mức {ten} ({}): {}", con.len(), con.join(" · "));
        }
    }
    (s, chi_tiet(ds, &ch))
}

fn chi_tiet(ds: &[KetQua], ch: &[Vec<[Vec<String>; 3]>]) -> String {
    let mut s = String::from("\n## Chi tiết ô × cấu hình\nCột: V · lật(ngoài dải nếp) · xuyên(ngoài dải)/sâu mm · bẹp(ngoài dải) · dải nếp/chạm (số tam giác) · cạnh min(p0,5) max(p99,5) · lồi/lõm · gồ/lõm cục bộ · trạng thái cũ/A/B\n");
    for i in 0..ds[0].o.len() {
        let o0 = &ds[0].o[i];
        let _ = writeln!(s, "\n**{} / {}** (vùng {} tam giác)", o0.tu_the, o0.vrm, o0.b.n_tri);
        for (k, c) in ds.iter().zip(ch) {
            let (o, x) = (&k.o[i], &c[i]);
            let (cs, b) = (&o.cs, &o.b);
            let tt = |v: &Vec<String>| if v.is_empty() { "đ" } else { "T" };
            let _ = writeln!(s, "- {:<10} V {:.3} · lật {}({}) · xuyên {}({})/{:.1} · bẹp {}({}) · dải/chạm {}/{} · cạnh {:.2}({:.2}) {:.2}({:.2}) · lồi {:.2}/{:.2} · gồ {:.2}/{:.2} · {}{}{}",
                k.ma, cs.v_v0, cs.lat, b.lat_ngoai, cs.xuyen_them, b.xuyen_ngoai, b.sau_mm, cs.bep05, b.bep_ngoai, b.dai, b.cham, cs.canh_min, b.canh_lo, cs.canh_max, b.canh_hi,
                cs.loi_mm, cs.lom_mm, b.go_mm, b.lom_cb_mm, tt(&x[0]), tt(&x[1]), tt(&x[2]));
        }
    }
    s
}
