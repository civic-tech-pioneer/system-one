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
        with tempfile.TemporaryDirectory() as tmp:
            modules = os.path.join(tmp, 'ui-src', 'node_modules')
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
            self.assertIn('node_modules', stderr.getvalue())


if __name__ == '__main__':
    unittest.main()
