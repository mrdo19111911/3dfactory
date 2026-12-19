"""Mo hinh DSTformer (MotionBERT) rut gon, CHI SUY LUAN.

Viet lai tu lib/model/DSTformer.py cua MotionBERT (Walter0807/MotionBERT,
Copyright Wentao Zhu va cong su, Apache License 2.0 - ban sao giay phep o
_trong_so/LICENSE_MotionBERT.txt). Thay doi: bo phan huan luyen (dropout,
drop path, khoi tao trong so, dem attention), dung scaled_dot_product_attention
cua torch cho nhanh. Ten tham so giu nguyen de nap dung trong so goc (strict).

Vao: [B, T, 17, 3] (x, y chuan hoa [-1,1], tin cay); ra: [B, T, 17, 3].
"""
from collections import OrderedDict

import torch
import torch.nn as nn
import torch.nn.functional as F


class MLP(nn.Module):
    def __init__(self, vao, an):
        super().__init__()
        self.fc1 = nn.Linear(vao, an)
        self.act = nn.GELU()
        self.fc2 = nn.Linear(an, vao)

    def forward(self, x):
        return self.fc2(self.act(self.fc1(x)))


class Attention(nn.Module):
    """Attention theo khong gian (giua cac khop) hoac thoi gian (giua cac khung)."""

    def __init__(self, dim, so_dau, che_do):
        super().__init__()
        self.so_dau = so_dau
        self.che_do = che_do
        self.qkv = nn.Linear(dim, dim * 3, bias=True)
        self.proj = nn.Linear(dim, dim)

    def forward(self, x, so_khung):
        bt, n, c = x.shape
        h = self.so_dau
        qkv = self.qkv(x).reshape(bt, n, 3, h, c // h).permute(2, 0, 3, 1, 4)
        q, k, v = qkv[0], qkv[1], qkv[2]  # [BT, H, N, c]
        if self.che_do == "spatial":
            y = F.scaled_dot_product_attention(q, k, v)
            y = y.transpose(1, 2).reshape(bt, n, c)
        else:
            def doi(t):  # [BT,H,N,c] -> [B,H,N,T,c]
                return t.reshape(-1, so_khung, h, n, c // h).permute(0, 2, 3, 1, 4)
            y = F.scaled_dot_product_attention(doi(q), doi(k), doi(v))
            y = y.permute(0, 3, 2, 1, 4).reshape(bt, n, c)
        return self.proj(y)


class Block(nn.Module):
    def __init__(self, dim, so_dau, ti_le_mlp, thu_tu):
        super().__init__()
        self.thu_tu = thu_tu  # "st": khong gian truoc, "ts": thoi gian truoc
        self.norm1_s = nn.LayerNorm(dim, eps=1e-6)
        self.norm1_t = nn.LayerNorm(dim, eps=1e-6)
        self.attn_s = Attention(dim, so_dau, "spatial")
        self.attn_t = Attention(dim, so_dau, "temporal")
        self.norm2_s = nn.LayerNorm(dim, eps=1e-6)
        self.norm2_t = nn.LayerNorm(dim, eps=1e-6)
        self.mlp_s = MLP(dim, int(dim * ti_le_mlp))
        self.mlp_t = MLP(dim, int(dim * ti_le_mlp))

    def _s(self, x, f):
        x = x + self.attn_s(self.norm1_s(x), f)
        return x + self.mlp_s(self.norm2_s(x))

    def _t(self, x, f):
        x = x + self.attn_t(self.norm1_t(x), f)
        return x + self.mlp_t(self.norm2_t(x))

    def forward(self, x, f):
        if self.thu_tu == "st":
            return self._t(self._s(x, f), f)
        return self._s(self._t(x, f), f)


class DSTformer(nn.Module):
    def __init__(self, dim_feat=256, dim_rep=512, depth=5, so_dau=8, ti_le_mlp=4,
                 so_khop=17, dai_toi_da=243):
        super().__init__()
        self.joints_embed = nn.Linear(3, dim_feat)
        self.blocks_st = nn.ModuleList([Block(dim_feat, so_dau, ti_le_mlp, "st") for _ in range(depth)])
        self.blocks_ts = nn.ModuleList([Block(dim_feat, so_dau, ti_le_mlp, "ts") for _ in range(depth)])
        self.norm = nn.LayerNorm(dim_feat, eps=1e-6)
        self.pre_logits = nn.Sequential(OrderedDict([("fc", nn.Linear(dim_feat, dim_rep)), ("act", nn.Tanh())]))
        self.head = nn.Linear(dim_rep, 3)
        self.temp_embed = nn.Parameter(torch.zeros(1, dai_toi_da, 1, dim_feat))
        self.pos_embed = nn.Parameter(torch.zeros(1, so_khop, dim_feat))
        self.ts_attn = nn.ModuleList([nn.Linear(dim_feat * 2, 2) for _ in range(depth)])

    def forward(self, x):
        b, f, j, c = x.shape
        x = self.joints_embed(x.reshape(-1, j, c)) + self.pos_embed
        d = x.shape[-1]
        x = (x.reshape(b, f, j, d) + self.temp_embed[:, :f]).reshape(b * f, j, d)
        for st, ts, att in zip(self.blocks_st, self.blocks_ts, self.ts_attn):
            x_st, x_ts = st(x, f), ts(x, f)
            a = att(torch.cat([x_st, x_ts], dim=-1)).softmax(dim=-1)
            x = x_st * a[:, :, 0:1] + x_ts * a[:, :, 1:2]
        x = self.pre_logits(self.norm(x).reshape(b, f, j, -1))
        return self.head(x)


def nap_mo_hinh(duong, thiet_bi):
    """Nap trong so MotionBERT-Lite (bo tien to 'module.' cua DataParallel)."""
    goc = torch.load(duong, map_location="cpu", weights_only=True)["model_pos"]
    sd = {k.removeprefix("module."): v for k, v in goc.items()}
    m = DSTformer()
    m.load_state_dict(sd, strict=True)
    return m.to(thiet_bi).eval()
