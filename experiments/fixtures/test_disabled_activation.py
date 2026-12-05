import unittest
from playwright.sync_api import sync_playwright


class DisabledActivationTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.pw = sync_playwright().start()
        cls.addClassCleanup(cls.pw.stop)
        cls.browser = cls.pw.chromium.launch(executable_path='/usr/bin/chromium', headless=True)
        cls.addClassCleanup(cls.browser.close)

    def setUp(self):
        self.page = self.browser.new_page()
        self.addCleanup(self.page.close)
        self.page.set_content('''<button id="before">Before</button>
          <button id="native" disabled>Native</button>
          <button id="unguarded" aria-disabled="true">Unguarded</button>
          <button id="guarded" aria-disabled="true">Guarded</button>
          <button id="after">After</button>
          <script>
          window.effects = [];
          for (const id of ['native','unguarded','guarded']) {
            const button = document.getElementById(id);
            button.addEventListener('click', () => {
              if (id === 'guarded' && button.getAttribute('aria-disabled') === 'true') return;
              effects.push(id);
            });
          }
          </script>''')

    def mouse(self, id):
        box = self.page.locator('#' + id).bounding_box()
        self.page.mouse.click(box['x'] + box['width']/2, box['y'] + box['height']/2)

    def effects(self):
        return self.page.evaluate('window.effects')

    def test_native_disables_and_skips_tab(self):
        self.mouse('native')
        self.page.locator('#before').focus()
        self.page.keyboard.press('Tab')
        self.assertEqual(self.page.evaluate('document.activeElement.id'), 'unguarded')
        self.assertEqual(self.effects(), [])

    def test_aria_only_does_not_block_activation(self):
        self.assertTrue(self.page.get_by_role('button', name='Unguarded', exact=True).is_disabled())
        self.mouse('unguarded')
        self.page.keyboard.press('Enter')
        self.page.keyboard.press('Space')
        self.assertEqual(self.effects(), ['unguarded'] * 3)

    def test_guarded_preserves_focus_but_blocks_activation(self):
        self.assertTrue(self.page.get_by_role('button', name='Guarded', exact=True).is_disabled())
        self.mouse('guarded')
        self.assertEqual(self.page.evaluate('document.activeElement.id'), 'guarded')
        self.page.keyboard.press('Enter')
        self.page.keyboard.press('Space')
        self.assertEqual(self.effects(), [])

    def test_enabled_positive_control(self):
        self.page.locator('#guarded').evaluate("e => e.setAttribute('aria-disabled', 'false')")
        self.assertFalse(self.page.get_by_role('button', name='Guarded', exact=True).is_disabled())
        self.mouse('guarded')
        self.page.keyboard.press('Enter')
        self.page.keyboard.press('Space')
        self.assertEqual(self.effects(), ['guarded'] * 3)
