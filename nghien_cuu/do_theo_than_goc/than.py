"""Thân Antonia trong hệ toạ độ của app (Y lên, mặt nhìn +z, mét) và động học thuận + LBS đúng như app."""
from __future__ import annotations

import numpy as np
from scipy.sparse import csr_matrix

from hinh import phap_dinh

NPZ = "D:/single-person-v4/newcharmorph/du_lieu/antonia_d.npz"
NGON = ("f_index", "f_middle", "f_ring", "f_pinky", "thumb")


def truc_app(x):
    return np.stack([x[..., 0], x[..., 2], -x[..., 1]], -1).astype(float)


def xoay(truc, do: float) -> np.ndarray:
    """Ma trận xoay quanh `truc` một góc `do` (độ)."""
    v = np.asarray(truc, float) * np.radians(do)
    return mu(v)


def mu(v) -> np.ndarray:
    """exp của véc-tơ xoay."""
    a = np.linalg.norm(v)
    k = np.array([[0, -v[2], v[1]], [v[2], 0, -v[0]], [-v[1], v[0], 0]])
    return np.eye(3) + np.sinc(a / np.pi) * k + 0.5 * np.sinc(a / 2 / np.pi) ** 2 * (k @ k)


def log(R) -> np.ndarray:
    """Véc-tơ xoay của ma trận (nghịch đảo của mu, góc < 180 độ)."""
    v = 0.5 * np.array([R[2, 1] - R[1, 2], R[0, 2] - R[2, 0], R[1, 0] - R[0, 1]])
    s = np.linalg.norm(v)
    return v if s < 1e-9 else v / s * np.arctan2(s, 0.5 * (np.trace(R) - 1))


class Than:
    def __init__(self):
        z = np.load(NPZ)
        self.V = truc_app(z["nen"][0])
        self.tam = z["tam"].astype(np.int64)
        n, self.ten = len(self.V), [str(t) for t in z["xuong.ten"]]
        self.W = csr_matrix((z["xuong.d_trong_so"], z["xuong.d_xuong"], z["xuong.d_con_tro"]), (n, len(self.ten))).toarray()
        self.cha = z["xuong.cha"].astype(int)
        self.khop = csr_matrix((z["xuong.k_trong_so"], z["xuong.k_chi_so"], z["xuong.k_con_tro"]), (250, n))
        self.lech = truc_app(z["xuong.k_lech"])
        self.id_dau, self.id_duoi = z["xuong.khop_dau"], z["xuong.khop_duoi"]
        self.dat(self.V)

    def dat(self, V):
        """Đổi hình thân (thanh trượt): khớp tính lại từ đỉnh như app."""
        self.V = np.asarray(V, float)
        k = self.khop @ self.V + self.lech
        self.dau, self.duoi = k[self.id_dau], k[self.id_duoi]
        self.N = phap_dinh(self.V, self.tam)
        return self

    def i(self, ten: str) -> int:
        return self.ten.index(ten)

    def nhom(self, W=None) -> np.ndarray:
        """Gộp trọng số 54 xương thành 15 nhóm (thân, 2 tay, 2 chân, 10 ngón) để hai chi cạnh nhau không kéo lẫn nhau."""
        Q = np.zeros((len(self.ten), 15))
        for k, t in enumerate(self.ten):
            p = t.endswith(".R")
            if t.startswith(NGON):
                Q[k, 5 + 5 * p + NGON.index(t.split(".")[0])] = 1
            elif t.startswith(("upper_arm", "forearm", "hand")):
                Q[k, 1 + p] = 1
            elif t.startswith(("thigh", "shin", "foot", "toe")):
                Q[k, 3 + p] = 1
            else:
                Q[k, 0] = 1
        return (self.W if W is None else W) @ Q

    def fk(self, R_cuc: dict[str, np.ndarray], goc=np.zeros(3)) -> np.ndarray:
        """Ma trận 54×3×4 từ phép xoay riêng (trục thế giới lúc nghỉ) của từng xương."""
        M = np.zeros((len(self.ten), 3, 4))
        for b, p in enumerate(self.cha):
            R = R_cuc.get(self.ten[b], np.eye(3))
            dau = self.dau[b] + goc if p < 0 else M[p, :, :3] @ self.dau[b] + M[p, :, 3]
            A = R if p < 0 else M[p, :, :3] @ R
            M[b, :, :3], M[b, :, 3] = A, dau - A @ self.dau[b]
        return M


def lbs(X, W, M) -> np.ndarray:
    return np.einsum("nij,nj->ni", np.tensordot(W, M[:, :, :3], 1), X) + W @ M[:, :, 3]


def khoi_phuc(th: Than, X) -> np.ndarray:
    """Ma trận xương app đã dùng để ra dáng X (bình phương tối thiểu, sai số 1e-7 m)."""
    A = np.hstack([th.W * th.V[:, [0]], th.W * th.V[:, [1]], th.W * th.V[:, [2]], th.W])
    S = np.linalg.solve(A.T @ A + 1e-10 * np.eye(A.shape[1]), A.T @ X)
    return S.reshape(4, len(th.ten), 3).transpose(1, 2, 0)
