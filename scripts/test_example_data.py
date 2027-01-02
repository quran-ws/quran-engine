#!/usr/bin/env python3
"""The Android and React Native examples open their files where scripts/sync-example-data.sh
puts them. The script runs on empty stand-ins, in a copy of its own folder, and each file that
an example's source names must then be there."""
import re
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGES = [f"{n:03d}" for n in (*range(1, 22), *range(440, 446), 582, 604)]


def synced(tree):
    (tree / "scripts").mkdir()
    for name in ("sync-example-data.sh", "mushafs.sh"):
        shutil.copy(ROOT / "scripts" / name, tree / "scripts")
    pages = tree / "dist" / "pages"
    pages.mkdir(parents=True)
    for name in ("atlas.qva", "ornaments.qvo", *(f"{p}.{e}" for p in PAGES for e in ("qvp", "qvl"))):
        (pages / name).touch()
    (tree / "dist" / "tajweed").mkdir()
    (tree / "dist" / "tajweed" / "dar-al-maarifa.qtd").touch()
    subprocess.run(["bash", str(tree / "scripts" / "sync-example-data.sh"), "android", "react-native"],
                   check=True, capture_output=True)


def constants(source):
    return dict(re.findall(r"""const (?:val )?([A-Z_]+) = ['"]([^'"]*)['"]""", source))


class ExampleData(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        cls.tree = Path(cls.tmp.name)
        synced(cls.tree)

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def there(self, assets, paths):
        self.assertTrue(paths, "the example's source names no file: this test no longer reads it")
        for path in paths:
            self.assertTrue((self.tree / assets / path).is_file(), f"{assets}/{path} is not synced")

    def test_android(self):
        source = (ROOT / "packages/android/example/src/main/kotlin/ws/quran/qvp/demo/MainActivity.kt").read_text()
        names = constants(source)
        paths = [re.sub(r"\$([A-Z_]+)", lambda m: names[m[1]], p).replace("$name", "001")
                 for p in re.findall(r'assets\.open\("([^"]+)"\)', source)]
        self.there("packages/android/example/src/main/assets", paths)

    def test_react_native(self):
        source = (ROOT / "packages/react-native/example/App.tsx").read_text()
        data = constants(source)["DATA"]
        paths = [data + rest for rest in re.findall(r"\$\{DATA\}([^`]+)`", source)]
        paths.append(constants(source)["TAJWEED_URI"])
        paths = [p.replace("asset://", "").replace("${pad3(pageNo)}", "001") for p in paths]
        self.there("packages/react-native/example/android/app/src/main/assets", paths)


if __name__ == "__main__":
    unittest.main()
