"""Crate renames must not rename player data paths or the separate registry repo."""
from contextlib import redirect_stdout
import importlib.util
import io
from pathlib import Path
import shutil
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("rename_crate", Path(__file__).resolve().parents[1] / "tools/rename_crate.py")
rename = importlib.util.module_from_spec(spec)
spec.loader.exec_module(rename)


class RenameCrateTests(unittest.TestCase):
    def test_manifest_and_crate_paths_change_without_touching_player_paths(self):
        source = '''[package]
name = "rustxcraft-mods"
[dependencies]
rustxcraft-mods = { path = "../rustxcraft-mods" }
[dev-dependencies.rustxcraft-mods]
path = "../crates/rustxcraft-mods"
# Put files in rustxcraft-mods/ and enable them in rustxcraft-mods.txt.
'''
        expected = '''[package]
name = "rustxcraft-mod-package"
[dependencies]
rustxcraft-mod-package = { path = "../rustxcraft-mod-package" }
[dev-dependencies.rustxcraft-mod-package]
path = "../crates/rustxcraft-mod-package"
# Put files in rustxcraft-mods/ and enable them in rustxcraft-mods.txt.
'''
        self.assertEqual(rename.rewrite("crates/rustxcraft-mods/Cargo.toml", source), expected)
        self.assertEqual(rename.destination("crates/rustxcraft-mods/tests/file.hmod"),
                         "crates/rustxcraft-mod-package/tests/file.hmod")
        self.assertEqual(rename.destination("crates/rustxcraft-mods-other/src/lib.rs"),
                         "crates/rustxcraft-mods-other/src/lib.rs")
        self.assertEqual(rename.rewrite("crates/rustxcraft-mod-registry/tests/submit.rs", '../rustxcraft-mods/tests/index'),
                         '../rustxcraft-mod-package/tests/index')

    def test_rust_library_identifiers_and_link_arguments_change(self):
        source = '''use rustxcraft_mods::{Content, Side};
mod rustxcraft_mods { fn fixture() {} }
let link = "rustxcraft_mods={}";
let module = rustxcraft_mods::Package;
fn rustxcraft_mods_test_name() {}
let folder = "rustxcraft-mods";
let registry = "https://github.com/rustxcraft-rust/rustxcraft-mods";
'''
        expected = '''use rustxcraft_mod_package::{Content, Side};
mod rustxcraft_mod_package { fn fixture() {} }
let link = "rustxcraft_mod_package={}";
let module = rustxcraft_mod_package::Package;
fn rustxcraft_mods_test_name() {}
let folder = "rustxcraft-mods";
let registry = "https://github.com/rustxcraft-rust/rustxcraft-mods";
'''
        self.assertEqual(rename.rewrite("launcher/src/native_mods/prebuilt.rs", source), expected)

    def test_generated_manifest_packages_do_not_rename_player_or_negative_strings(self):
        source = '''for name in [
    "rustxcraft-mods",
] { let dependency = path_dep(&format!("../{name}")); }
let folder = "rustxcraft-mods";
assert!(!dependencies.contains_key("rustxcraft-mods"));
'''
        expected = '''for name in [
    "rustxcraft-mod-package",
] { let dependency = path_dep(&format!("../{name}")); }
let folder = "rustxcraft-mods";
assert!(!dependencies.contains_key("rustxcraft-mods"));
'''
        self.assertEqual(rename.rewrite("launcher/src/native_mods/api.rs", source), expected)
        self.assertEqual(rename.rewrite("launcher/src/export.rs", source), source)

    @unittest.skipUnless(shutil.which("rustfmt"), "requires rustfmt")
    def test_verify_rejects_an_unchanged_file_that_still_needs_the_mapping(self):
        with TemporaryDirectory() as directory, patch.object(rename, "ROOT", Path(directory)):
            crate = rename.ROOT / rename.OLD_PATH
            crate.mkdir(parents=True)
            (crate / "Cargo.toml").write_text('[package]\nname = "rustxcraft-mods"\n')
            consumer = rename.ROOT / "consumer.rs"
            consumer.write_text("use rustxcraft_mods::Manifest;\n")
            rename.run("git", "init", "-q")
            rename.run("git", "add", "--", rename.OLD_PATH, "consumer.rs")
            rename.run("git", "-c", "user.name=Test", "-c", "user.email=test@example.invalid",
                       "commit", "-qm", "Baseline")
            rename.run("git", "mv", rename.OLD_PATH, rename.NEW_PATH)
            (rename.ROOT / rename.NEW_PATH / "Cargo.toml").write_text(
                '[package]\nname = "rustxcraft-mod-package"\n', newline="\n")
            with self.assertRaisesRegex(AssertionError, "unexpected content change: consumer.rs"):
                rename.verify("HEAD")
            consumer.write_text("use rustxcraft_mod_package::Manifest;\n", newline="\n")
            with redirect_stdout(io.StringIO()):
                rename.verify("HEAD")

    def test_book_filters_and_translations_obey_the_boundary(self):
        source = '{{#include ../../crates/rustxcraft-mods/src/lib.rs}}\n(crates/rustxcraft-mods)\ncrates/rustxcraft-mods/**\n'
        expected = '{{#include ../../crates/rustxcraft-mod-package/src/lib.rs}}\n(crates/rustxcraft-mod-package)\ncrates/rustxcraft-mod-package/**\n'
        self.assertEqual(rename.rewrite("docs/modding/src/reference.md", source), expected)
        translation = '{"native.mods": "In rustxcraft-mods; internal type rustxcraft_mods::Package"}'
        self.assertEqual(rename.rewrite("crates/rustxcraft-client/assets/rustxcraft/lang/en_us.json", translation), translation)
        self.assertEqual(rename.rewrite("roadmap/roadmap.toml", 'dev = "rustxcraft-mods/native/"'),
                         'dev = "rustxcraft-mods/native/"')


if __name__ == "__main__":
    unittest.main()
