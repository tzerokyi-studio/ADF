"""Scoped local PDF cover-up versus removal counterexample."""
import hashlib
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
import unittest

import pymupdf as fitz


class PdfRedactionTests(unittest.TestCase):
    def test_overlay_and_redaction_have_different_hidden_content(self):
        with TemporaryDirectory() as d:
            root = Path(d)
            source, cover, removed = [root / (name + '.pdf') for name in ('source', 'cover', 'removed')]
            marker = 'SYNTHETIC-PRIVATE-942'
            public = 'Public text stays.'
            with fitz.open() as doc:
                page = doc.new_page(width=300, height=200)
                page.insert_text((30, 50), marker, fontsize=12)
                page.insert_text((30, 120), public, fontsize=12)
                doc.set_metadata({'title': marker})
                doc.save(source)
            original = hashlib.sha256(source.read_bytes()).hexdigest()
            with fitz.open(source) as doc:
                rect = doc[0].search_for(marker)[0]
                rect = fitz.Rect(rect.x0-2, rect.y0-2, rect.x1+2, rect.y1+2)
                doc[0].draw_rect(rect, color=None, fill=(0,0,0), overlay=True)
                doc.save(cover)
            with fitz.open(source) as doc:
                doc[0].add_redact_annot(rect, fill=(0,0,0), cross_out=False)
                doc[0].apply_redactions()
                doc.set_metadata({})
                doc.save(removed, garbage=4, deflate=True)
            def observe(path):
                with fitz.open(path) as doc:
                    interior = fitz.Rect(rect.x0+3, rect.y0+3, rect.x1-3, rect.y1-3)
                    return (doc[0].get_pixmap(alpha=False, clip=interior).samples,
                            doc[0].get_pixmap(alpha=False, clip=fitz.Rect(0, 90, 300, 150)).samples,
                            doc[0].get_text(), doc.metadata['title'])
            original_pixels, original_public, _, _ = observe(source)
            covered_pixels, covered_public, covered_text, covered_title = observe(cover)
            removed_pixels, removed_public, removed_text, removed_title = observe(removed)
            self.assertNotEqual(original_pixels, covered_pixels)
            self.assertEqual(covered_pixels, removed_pixels)
            self.assertEqual(set(removed_pixels), {0})
            self.assertEqual(original_public, covered_public)
            self.assertEqual(original_public, removed_public)
            self.assertIn(marker, covered_text)
            self.assertEqual(covered_title, marker)
            self.assertNotIn(marker, removed_text)
            self.assertNotIn(marker, removed_title)
            self.assertIn(public, removed_text)
            for path, should_find in [(cover, True), (removed, False)]:
                text = subprocess.check_output(['pdftotext', str(path), '-'], timeout=10).decode()
                self.assertEqual(marker in text, should_find)
                self.assertIn(public, text)
            self.assertEqual(hashlib.sha256(source.read_bytes()).hexdigest(), original)


if __name__ == '__main__':
    unittest.main()
