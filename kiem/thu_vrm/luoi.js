// Đo lưới sau skinning + biểu cảm (morph) ở toạ độ thế giới.
import { Vector3 } from 'three';

/** Cập nhật ma trận thế giới và bộ xương của mọi SkinnedMesh. */
export function cap_nhat_xuong(vrm) {
  vrm.scene.updateMatrixWorld(true);
  vrm.scene.traverse((o) => { if (o.isSkinnedMesh) o.skeleton.update(); });
}

/** Chụp vị trí đỉnh (Float32Array mỗi mesh) sau skinning + morph, toạ độ thế giới. */
export function chup_luoi(vrm) {
  const ra = [];
  const v = new Vector3();
  vrm.scene.traverse((o) => {
    if (!o.isMesh) return;
    const n = o.geometry.attributes.position.count;
    const a = new Float32Array(n * 3);
    for (let i = 0; i < n; i++) {
      o.getVertexPosition(i, v);
      v.applyMatrix4(o.matrixWorld);
      a[i * 3] = v.x; a[i * 3 + 1] = v.y; a[i * 3 + 2] = v.z;
    }
    ra.push({ ten: o.name, a });
  });
  return ra;
}

/** Hộp bao + cờ NaN của một ảnh chụp lưới. */
export function hop_bao(chup) {
  const min = [Infinity, Infinity, Infinity], max = [-Infinity, -Infinity, -Infinity];
  let nan = 0, so_dinh = 0;
  for (const { a } of chup) {
    so_dinh += a.length / 3;
    for (let i = 0; i < a.length; i++) {
      const x = a[i];
      if (!Number.isFinite(x)) { nan++; continue; }
      const k = i % 3;
      if (x < min[k]) min[k] = x;
      if (x > max[k]) max[k] = x;
    }
  }
  const kt = max.map((m, k) => m - min[k]);
  return { min, max, rong_x: kt[0], cao_y: kt[1], sau_z: kt[2], so_dinh, so_nan: nan };
}

/** Số đỉnh dịch > nguong_m (mét) và dịch lớn nhất (mm) giữa hai ảnh chụp cùng cấu trúc. */
export function dich_chuyen(a, b, nguong_m = 0.0001) {
  let so = 0, lon = 0;
  for (let m = 0; m < a.length; m++) {
    const p = a[m].a, q = b[m].a;
    for (let i = 0; i < p.length; i += 3) {
      const d = Math.hypot(p[i] - q[i], p[i + 1] - q[i + 1], p[i + 2] - q[i + 2]);
      if (d > nguong_m) so++;
      if (d > lon) lon = d;
    }
  }
  return { so_dinh_dich: so, lon_nhat_mm: lon * 1000 };
}
