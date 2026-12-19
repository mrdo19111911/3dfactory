//! Chạy một lệnh của plugin: kiểm yêu cầu → thế chỗ → chạy chương trình → kiểm file ra.

use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use xuong_loi::{KetQua, Loi, YeuCau};

use crate::mo_ta::{DoiSo, LenhNap, NoiDung};
use crate::thay::NguCanh;
use crate::tien_trinh::{self, duoi, DauRa};

const DUOI_LOI: usize = 2000;
const DUOI_VAN_BAN: usize = 20_000;

pub(crate) fn chay(nd: &NoiDung, lenh: &str, yc: &YeuCau, huy: &AtomicBool) -> Result<KetQua, Loi> {
    let t0 = Instant::now();
    let l = nd
        .lenh
        .iter()
        .find(|l| l.mo_ta.ten == lenh)
        .ok_or_else(|| Loi::KhongThay(format!("plugin `{}` không có lệnh `{lenh}`", nd.ten)))?;
    let tham_so = l.mo_ta.kiem(&nd.ten, yc)?;
    let noi = format!("{}.{lenh}", nd.ten);
    let nc = NguCanh { noi: &noi, yc, tham_so: &tham_so, thu_muc_plugin: &nd.thu_muc };

    let chuong_trinh = nc.the(&nd.chuong_trinh, "chuong_trinh")?;
    let thu_muc_chay = nc.the(&nd.thu_muc_chay, "thu_muc_chay")?;
    if !Path::new(&thu_muc_chay).is_dir() {
        return Err(Loi::KhongThay(format!("{noi}: thư mục chạy không có: {thu_muc_chay}")));
    }
    let mut cmd = Command::new(&chuong_trinh);
    cmd.current_dir(&thu_muc_chay).args(lap_doi_so(l, &nc)?);
    for (k, m) in &nd.moi_truong {
        cmd.env(k, nc.the(m, &format!("moi_truong.{k}"))?);
    }
    for tep in yc.ra.values() {
        if let Some(cha) = tep.parent().filter(|c| !c.as_os_str().is_empty()) {
            fs::create_dir_all(cha)
                .map_err(|e| Loi::Dia(format!("{noi}: không tạo được thư mục {}: {e}", cha.display())))?;
        }
    }

    let dr = tien_trinh::chay(&mut cmd, Duration::from_secs(nd.qua_gio_giay), huy).map_err(|e| match e.kind() {
        io::ErrorKind::NotFound => Loi::KhongThay(format!("{noi}: không tìm thấy chương trình: {chuong_trinh}")),
        _ => Loi::ChayLoi(format!("{noi}: không khởi động được chương trình {chuong_trinh}: {e}")),
    })?;
    ket_luan(&noi, nd.qua_gio_giay, l, yc, dr, t0)
}

/// Dựng danh sách đối số: thế chỗ từng phần tử, bỏ nguyên nhóm nào nhắc tới thứ không có.
fn lap_doi_so(l: &LenhNap, nc: &NguCanh) -> Result<Vec<String>, Loi> {
    let mut kq = Vec::new();
    for d in &l.doi_so {
        match d {
            DoiSo::Don(m) => kq.push(nc.the(m, "doi_so")?),
            DoiSo::Nhom(ds) => {
                if ds.iter().any(|m| nc.thieu(m).is_some()) {
                    continue;
                }
                for m in ds {
                    kq.push(nc.the(m, "doi_so")?);
                }
            }
        }
    }
    Ok(kq)
}

/// Từ đầu ra của tiến trình, quyết định thành công hay lỗi theo "Quy ước chạy" của README.
fn ket_luan(noi: &str, qua_gio: u64, l: &LenhNap, yc: &YeuCau, dr: DauRa, t0: Instant) -> Result<KetQua, Loi> {
    let stdout = String::from_utf8_lossy(&dr.stdout);
    let stderr = String::from_utf8_lossy(&dr.stderr);
    let kem = || {
        format!(
            "\n--- cuối stderr ---\n{}\n--- cuối stdout ---\n{}",
            duoi(stderr.trim_end(), DUOI_LOI),
            duoi(stdout.trim_end(), DUOI_LOI)
        )
    };
    if dr.huy {
        return Err(Loi::ChayLoi(crate::DA_HUY.into()));
    }
    if dr.qua_gio {
        return Err(Loi::ChayLoi(format!("{noi}: quá giờ ({qua_gio} giây), đã giết tiến trình{}", kem())));
    }
    match dr.ma {
        Some(0) => {}
        Some(ma) => return Err(Loi::ChayLoi(format!("{noi}: chương trình thoát với mã {ma}{}", kem()))),
        None => return Err(Loi::ChayLoi(format!("{noi}: chương trình bị dừng, không có mã thoát{}", kem()))),
    }
    // ghi stdout vào cổng `van_ban_ra` TRƯỚC khi kiểm file ra (ghi nguyên byte, không đổi mã)
    if let Some(cong) = &l.van_ban_ra {
        let tep = &yc.ra[cong];
        fs::write(tep, &dr.stdout).map_err(|e| Loi::Dia(format!("{noi}: không ghi được {}: {e}", tep.display())))?;
    }
    for c in &l.mo_ta.ra {
        let tep = &yc.ra[&c.ten];
        if !tep.is_file() {
            return Err(Loi::ChayLoi(format!(
                "{noi}: chương trình thoát mã 0 nhưng không ghi file ra của cổng `{}`: {}{}",
                c.ten,
                tep.display(),
                kem()
            )));
        }
    }
    Ok(KetQua {
        ra: yc.ra.clone(),
        van_ban: duoi(&stdout, DUOI_VAN_BAN).to_string(),
        thoi_gian_ms: t0.elapsed().as_millis(),
    })
}
