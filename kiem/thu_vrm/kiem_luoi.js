// Kiểm LƯỚI so với xương: lưới sau skinning ở tư thế nghỉ so với POSITION thô (tư thế A của nút mesh).
// Bắt lỗi "bậc thang"/gãy khúc do xương không khớp lưới (xương chuẩn hoá thì không thấy được).
// Hai số: (1) tỉ lệ độ dài cạnh nhỏ nhất (sau/thô); (2) số cạnh có góc nhị diện đổi > 20 độ.
// Ngưỡng nằm GIỮA tốt và lỗi do người kiểm đo: lỗi cũ 0,043 và 209 cạnh; k8 tốt 0,53 và 28; phu sau sửa 0,61 và 21.
// Trượt khi tỉ lệ < 0,25 (cách lỗi ~6 lần, cách tốt ~2 lần) HOẶC số cạnh > 100 (giữa 28 và 209).
import { Vector3 } from 'three';
import { cap_nhat_xuong } from './luoi.js';

export const NGUONG_TI_LE_CANH = 0.25;
export const NGUONG_SO_CANH_GAP = 100;
const GOC_GAP_RAD = (20 * Math.PI) / 180;
const CANH_TOI_THIEU_M = 1e-5; // bỏ cạnh thô gần như suy biến (tỉ lệ vô nghĩa)

function chup_hai(o) {
  const n = o.geometry.attributes.position.count;
  const da = new Float32Array(n * 3), tho = new Float32Array(n * 3), v = new Vector3();
  for (let i = 0; i < n; i++) {
    o.getVertexPosition(i, v).applyMatrix4(o.matrixWorld);
    da.set([v.x, v.y, v.z], i * 3);
    v.fromBufferAttribute(o.geometry.attributes.position, i).applyMatrix4(o.matrixWorld);
    tho.set([v.x, v.y, v.z], i * 3);
  }
  return { da, tho };
}

/** Pháp tuyến đơn vị từng tam giác (0,0,0 nếu suy biến). */
function phap_tuyen(p, tam) {
  const nt = tam.length / 3, ra = new Float32Array(nt * 3);
  for (let t = 0; t < nt; t++) {
    const a = tam[t * 3] * 3, b = tam[t * 3 + 1] * 3, c = tam[t * 3 + 2] * 3;
    const ux = p[b] - p[a], uy = p[b + 1] - p[a + 1], uz = p[b + 2] - p[a + 2];
    const vx = p[c] - p[a], vy = p[c + 1] - p[a + 1], vz = p[c + 2] - p[a + 2];
    const x = uy * vz - uz * vy, y = uz * vx - ux * vz, z = ux * vy - uy * vx;
    const l = Math.hypot(x, y, z);
    if (l > 1e-12) { ra[t * 3] = x / l; ra[t * 3 + 1] = y / l; ra[t * 3 + 2] = z / l; }
  }
  return ra;
}

const dai = (p, a, b) => Math.hypot(p[a * 3] - p[b * 3], p[a * 3 + 1] - p[b * 3 + 1], p[a * 3 + 2] - p[b * 3 + 2]);
const goc = (n, s, t) => Math.acos(Math.max(-1, Math.min(1, n[s * 3] * n[t * 3] + n[s * 3 + 1] * n[t * 3 + 1] + n[s * 3 + 2] * n[t * 3 + 2])));

/** Đo một mesh: { ti_le_min, so_canh, so_canh_gap }. Nhị diện chỉ tính cạnh kề >= 2 tam giác. */
function do_mesh(o) {
  const { da, tho } = chup_hai(o);
  const idx = o.geometry.index ? o.geometry.index.array : Uint32Array.from({ length: da.length / 3 }, (_, i) => i);
  const nt = idx.length / 3, n = da.length / 3;
  const nd = phap_tuyen(da, idx), nr = phap_tuyen(tho, idx);
  const ke = new Map(); // khoá cạnh -> tam giác đầu (>=0), hoặc -1 nếu đã gặp 2+ lần
  let ti_le_min = Infinity, so_canh = 0, so_gap = 0;
  for (let t = 0; t < nt; t++) {
    for (let k = 0; k < 3; k++) {
      const a = idx[t * 3 + k], b = idx[t * 3 + (k + 1) % 3];
      const khoa = a < b ? a * n + b : b * n + a;
      const s = ke.get(khoa);
      if (s === undefined) {
        ke.set(khoa, t);
        const lr = dai(tho, a, b); // tỉ lệ đo trên MỌI cạnh duy nhất (cả cạnh biên)
        if (lr > CANH_TOI_THIEU_M) ti_le_min = Math.min(ti_le_min, dai(da, a, b) / lr);
        continue;
      }
      if (s < 0) continue;
      ke.set(khoa, -1);
      so_canh++;
      if (Math.abs(goc(nd, s, t) - goc(nr, s, t)) > GOC_GAP_RAD) so_gap++;
    }
  }
  return { ti_le_min, so_canh, so_canh_gap: so_gap };
}

export function kiem_luoi(vrm) {
  vrm.update(0);
  cap_nhat_xuong(vrm);
  const ds = [];
  vrm.scene.traverse((o) => { if (o.isSkinnedMesh) ds.push(do_mesh(o)); });
  const ti_le = Math.min(...ds.map((d) => d.ti_le_min));
  const gap = ds.reduce((s, d) => s + d.so_canh_gap, 0);
  const dat = ds.length > 0 && Number.isFinite(ti_le) && ti_le >= NGUONG_TI_LE_CANH && gap <= NGUONG_SO_CANH_GAP;
  return { nguong_ti_le_canh: NGUONG_TI_LE_CANH, nguong_so_canh_gap: NGUONG_SO_CANH_GAP, so_mesh: ds.length,
    ti_le_canh_nho_nhat: ti_le, so_canh_gap_tren_20do: gap, so_canh_nhi_dien: ds.reduce((s, d) => s + d.so_canh, 0), dat };
}
