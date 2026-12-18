"""The preview checks effective manifest values (F-KEY-1)."""
import os
import tempfile
import unittest
from unittest.mock import patch

import preview_judge


class ManifestS509(unittest.TestCase):
    def manifests(self, manifest):
        with tempfile.TemporaryDirectory() as tmp:
            with open(os.path.join(tmp, 'mod.toml'), 'w') as f:
                f.write(manifest)
            os.makedirs(os.path.join(tmp, 'fake', 'wit'))
            with open(os.path.join(tmp, 'fake', 'wit', 'world.wit'), 'w') as f:
                f.write('world system-one {}\n')
            with open(os.path.join(tmp, 'fake', 'mod.toml'), 'w') as f:
                f.write('')
            with patch.object(preview_judge, 'ROOT', tmp), \
                 patch.object(preview_judge, 'assert_declared_imports'), \
                 patch.object(preview_judge, 'declared_imports', return_value=[]), \
                 patch.object(preview_judge, 'assert_component_imports'):
                preview_judge.manifests()

    def test_ac1_S517_invalid_fake_manifest_names_fake(self):
        with tempfile.TemporaryDirectory() as tmp:
            with open(os.path.join(tmp, 'mod.toml'), 'w') as f:
                f.write('[request_scopes]\n"mods:gateway/send" = "api.typesafe.ai"\n')
            os.makedirs(os.path.join(tmp, 'fake'))
            with open(os.path.join(tmp, 'fake', 'mod.toml'), 'w') as f:
                f.write('[broken\n')
            with patch.object(preview_judge, 'ROOT', tmp), \
                 patch.object(preview_judge, 'assert_declared_imports'), \
                 patch.object(preview_judge, 'assert_component_imports'):
                with self.assertRaisesRegex(AssertionError, 'fake/mod.toml'):
                    preview_judge.manifests()

    def test_ac1_exact_scope_passes(self):
        self.manifests('[request_scopes]\n"mods:gateway/send" = "api.typesafe.ai"\n')

    def test_ac1_comments_and_spacing_pass(self):
        self.manifests('# judge = true\n# [http]\n[ request_scopes ]\n'
                       '"mods:gateway/send" = "api.typesafe.ai"  # exact scope\n')

    def test_ac1_duplicate_scope_has_guard_message(self):
        with self.assertRaisesRegex(AssertionError, 'request_scopes'):
            self.manifests('[request_scopes]\n"mods:gateway/send" = "api.typesafe.ai"\n'
                           '"mods:gateway/send" = "other.example"\n')

    def test_adv_S505_gateway_scope_widened_behind_comment(self):
        with self.assertRaisesRegex(AssertionError, 'request_scopes'):
            self.manifests('[request_scopes]\n'
                           '# "mods:gateway/send" = "api.typesafe.ai"\n'
                           '"mods:gateway/send" = "api.typesafe.ai other.example"\n')

    def test_ac2_effective_judge_or_http_is_rejected(self):
        base = '[request_scopes]\n"mods:gateway/send" = "api.typesafe.ai"\n'
        for manifest in ('judge=true\n' + base,
                         base + '\n[ http ]\nallowed = true\n',
                         base + '\n[judge]\nenabled = true\n'):
            with self.subTest(manifest=manifest), self.assertRaises(AssertionError):
                self.manifests(manifest)
