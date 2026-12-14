"""F-TRY-1: manual preview cleanup is visible and the journey still runs."""
import contextlib
import io
import os
import tempfile
import unittest
from unittest.mock import patch

import preview_judge


class MainS509(unittest.TestCase):
    def test_ac2_removes_node_modules_with_notice(self):
        for linked in (False, True):
            with self.subTest(linked=linked):
                self.check_cleanup(linked)

    def check_cleanup(self, linked):
        with tempfile.TemporaryDirectory() as tmp:
            modules = os.path.join(tmp, 'ui-src', 'node_modules')
            if linked:
                target = os.path.join(tmp, 'target')
                os.makedirs(target)
                os.makedirs(os.path.dirname(modules))
                os.symlink(target, modules)
            else:
                os.makedirs(modules)
            stderr = io.StringIO()
            with patch.object(preview_judge, 'ROOT', tmp), \
                 patch.object(preview_judge, 'contract_file'), \
                 patch.object(preview_judge, 'manifests'), \
                 patch.object(preview_judge, 'error_cases'), \
                 patch.object(preview_judge, 'model_failures'), \
                 patch.object(preview_judge, 'regress_S453_replay_keeps_failure_notice'), \
                 patch.object(preview_judge, 'regress_S355_success_clears_notice_and_retry_sends_once'), \
                 patch.object(preview_judge, 'regress_S453_full_share_notice_reaches_page'), \
                 contextlib.redirect_stderr(stderr):
                preview_judge.main()
            self.assertFalse(os.path.exists(modules))
            self.assertEqual(stderr.getvalue(),
                             'preview removed ui-src/node_modules to avoid mod symlinks\n')
            if linked:
                self.assertTrue(os.path.isdir(target))


if __name__ == '__main__':
    unittest.main()
