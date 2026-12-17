"""Kiểm tra Cargo.toml: hồ sơ dev (và test kế thừa dev) dùng debuginfo rút gọn, dependency không debuginfo.

Dùng: python tools/check_profile.py   (chạy được từ bất kỳ thư mục nào; chỉ dùng thư viện chuẩn)
Thoát 0 khi đúng, 1 khi sai. Lý do: debuginfo đầy đủ làm mỗi file test tích hợp mang một .pdb lớn và
mỗi lần build lại để lại thêm một bản (xem tools/clean_build.py).
"""

import sys
import tomllib
from pathlib import Path

ALLOWED = {"line-tables-only", "limited", 0, False, "none"}


def main() -> int:
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(encoding="utf-8", errors="replace")  # console Windows mặc định cp1252
    cargo = Path(__file__).resolve().parent.parent / "Cargo.toml"
    prof = tomllib.loads(cargo.read_text(encoding="utf-8")).get("profile", {})
    errors = []
    dev = prof.get("dev", {})
    if dev.get("debug") not in ALLOWED:
        errors.append(f"Cargo.toml: [profile.dev] debug phải là \"line-tables-only\" hoặc tắt, hiện là {dev.get('debug')!r}")
    if dev.get("debug") in (True, 2, "full"):
        errors.append("Cargo.toml: [profile.dev] debug đang là debuginfo đầy đủ")
    if "test" in prof and prof["test"].get("debug") in (True, 2, "full"):
        errors.append("Cargo.toml: [profile.test] debug đang là debuginfo đầy đủ")
    if dev.get("package", {}).get("*", {}).get("debug") not in (False, 0, "none"):
        errors.append('Cargo.toml: [profile.dev.package."*"] debug phải là false')
    for e in errors:
        print(e)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
