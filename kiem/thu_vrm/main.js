// Điểm vào: chỉ nối các kiểm lại và ghi kết quả.
import { loi_console, canh_bao_console } from './loi_bat.js';
import { nap_vrm } from './nap_vrm.js';
import { kiem_nap } from './kiem_nap.js';
import { kiem_humanoid } from './kiem_humanoid.js';
import { kiem_tu_the } from './kiem_tu_the.js';
import { kiem_luoi } from './kiem_luoi.js';
import { kiem_bieu_cam } from './kiem_bieu_cam.js';
import { kiem_hoat_anh } from './kiem_hoat_anh.js';
import { ve_khung } from './ve_khung.js';
import { ghi_ket_qua } from './ket_qua.js';

async function chay() {
  const tep = new URLSearchParams(location.search).get('tep');
  const ket = { tep, ngay_gio: new Date().toISOString() };
  try {
    if (!tep) throw new Error('thiếu tham số ?tep=');
    const { gltf, vrm } = await nap_vrm(tep);
    ket.nap = kiem_nap(gltf, vrm, loi_console, 0);
    if (!vrm) throw new Error('GLTFLoader không trả gltf.userData.vrm');
    ket.humanoid = kiem_humanoid(vrm);
    ket.tu_the = kiem_tu_the(vrm);
    ket.luoi = kiem_luoi(vrm);
    ket.bieu_cam = kiem_bieu_cam(vrm);
    ket.ve = ve_khung(vrm);
    ket.hoat_anh = kiem_hoat_anh(gltf, vrm);
    ket.nap.loi_console = loi_console.slice();
    ket.nap.dat = ket.nap.dat && loi_console.length === 0;
  } catch (e) {
    ket.loi_ngoai_le = String(e && e.stack ? e.stack : e);
  }
  ket.loi_console = loi_console.slice();
  ket.canh_bao_console = canh_bao_console.slice();
  ghi_ket_qua(ket);
}

chay();
