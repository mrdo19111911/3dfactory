//! Thăm dò: khung thật A có những xương nào ở bàn chân (để suy bề ngang đế). `cargo run -q -p xuong-dong-tac --offline --example do_xuong_ban_chan`
use std::path::Path;
use xuong_kieu::kieu::TuyChonDung;
use xuong_nguon::dung::tu_newcharmorph;

fn main() {
    let goc = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("..");
    let nv = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nap");
    let ts = xuong_nguon::tham_so::nap(&goc.join("newcharmorph").join("du_lieu").join("tham_so_makima.json")).expect("ts");
    let kq = tu_newcharmorph(&nv, &ts, &TuyChonDung { ha_tay_do: 45.0, so_xuong_moi_dinh: 0 }).expect("dung");
    let k = kq.nv.khung;
    println!("{} xuong", k.so_xuong());
    for (i, x) in k.xuong.iter().enumerate() {
        let t = x.ten.to_lowercase();
        if ["foot", "toe", "heel", "ball", "ankle", "feet"].iter().any(|p| t.contains(p)) {
            let d = x.nghi.w_axis;
            println!("{i} {} cha={:?} lop={:?} dau=({:.4},{:.4},{:.4}) dai={:.4} vrm={:?}", x.ten, x.cha, x.lop, d.x, d.y, d.z, x.dai, k.vrm_cua(i).map(|t| t.ten()));
        }
    }
}
