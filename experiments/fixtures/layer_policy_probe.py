"""Bounded single-client layer-policy comparison, not a window manager."""
from dataclasses import dataclass
from enum import Enum, auto
import unittest


class Role(Enum):
    WORKSPACE = auto()
    TOOL = auto()
    POPUP = auto()
    MODAL = auto()
    PAINT = auto()


@dataclass(frozen=True)
class Layer:
    name: str
    role: Role
    rect: tuple[int, int, int, int]
    parent: str | None = None
    outside_dismiss: bool = False
    escape_dismiss: bool = True
    action: str | None = None

    def contains(self, point):
        x, y, w, h = self.rect
        return x <= point[0] < x + w and y <= point[1] < y + h

    @property
    def transient(self):
        return self.role in (Role.MODAL, Role.POPUP)


class Client:
    """Synthetic application handlers; no framework or OS input is driven."""

    def __init__(self):
        self.root = Layer('workspace', Role.WORKSPACE, (0, 24, 300, 176), action='edit')
        self.layers = [self.root]
        self.effects = []

    def top_transient(self):
        return next((layer for layer in reversed(self.layers) if layer.transient), None)

    def show(self, layer):
        if layer.name in [item.name for item in self.layers]:
            raise ValueError('duplicate layer')
        barrier = self.top_transient()
        if layer.role is Role.TOOL:
            index = next((i for i, item in enumerate(self.layers)
                          if item.transient or item.role is Role.PAINT), len(self.layers))
        elif layer.transient:
            if layer.parent not in [item.name for item in self.layers
                                    if item.role is not Role.PAINT]:
                raise ValueError('missing owner')
            if barrier and layer.parent != barrier.name:
                raise ValueError('unrelated transient behind active barrier')
            index = next((i for i, item in enumerate(self.layers)
                          if item.role is Role.PAINT), len(self.layers))
        elif layer.role is Role.PAINT:
            index = len(self.layers)
        else:
            raise ValueError('one root only')
        self.layers.insert(index, layer)

    def click(self, point, *, opens=None):
        if not self.root.contains(point):
            return 'host'
        for layer in reversed(self.layers):
            if layer.role is Role.PAINT:
                continue
            if layer.contains(point):
                if layer.action is not None:
                    self.effects.append(layer.action)
                if opens is not None:
                    if opens.parent != layer.name:
                        raise ValueError('wrong opening owner')
                    self.show(opens)
                return layer.name
            if layer.transient:
                if layer.outside_dismiss:
                    self.layers.remove(layer)
                    self.effects.append('dismiss:' + layer.name)
                return layer.name
        raise AssertionError('root should own client point')

    def escape(self):
        layer = self.top_transient()
        if layer is None:
            return 'unhandled'
        if layer.escape_dismiss:
            self.layers.remove(layer)
            self.effects.append('dismiss:' + layer.name)
        return layer.name


def tool(name='island'):
    return Layer(name, Role.TOOL, (180, 60, 100, 100), action='adjust:' + name)


def popup(name='picker', parent='workspace'):
    return Layer(name, Role.POPUP, (100, 60, 60, 60), parent, True, True, 'choose')


def modal():
    return Layer('confirm', Role.MODAL, (80, 60, 100, 100), 'workspace', False, False, 'confirm')


def latest_above_everything(layers, new):
    return [*layers, new]


def top_grabs_every_click(layers, point):
    return layers[-1].name


class LayerPolicyTests(unittest.TestCase):
    def test_new_peer_above_old_and_overlap(self):
        app = Client()
        app.show(tool('old'))
        app.show(tool('new'))
        self.assertEqual(app.click((200, 80)), 'new')
        self.assertEqual(app.effects, ['adjust:new'])

    def test_island_outside_click_reaches_workspace(self):
        app = Client()
        app.show(tool())
        self.assertEqual(top_grabs_every_click(app.layers, (30, 80)), 'island')
        self.assertEqual(app.click((30, 80)), 'workspace')
        self.assertEqual(app.click((200, 80)), 'island')
        self.assertEqual(app.effects, ['edit', 'adjust:island'])

    def test_new_tool_does_not_break_modal(self):
        app = Client()
        app.show(modal())
        self.assertEqual(latest_above_everything(app.layers, tool())[-1].name, 'island')
        app.show(tool())
        self.assertEqual([item.name for item in app.layers], ['workspace', 'island', 'confirm'])
        self.assertEqual(app.click((200, 80)), 'confirm')
        self.assertEqual(app.escape(), 'confirm')
        self.assertEqual(app.effects, [])

    def test_popup_outside_is_consumed_not_replayed(self):
        app = Client()
        app.show(tool())
        app.show(popup())
        self.assertEqual(app.click((200, 80)), 'picker')
        self.assertEqual(app.effects, ['dismiss:picker'])
        self.assertEqual(app.click((200, 80)), 'island')
        self.assertEqual(app.effects, ['dismiss:picker', 'adjust:island'])

    def test_opening_event_and_inside_click_do_not_dismiss(self):
        app = Client()
        self.assertEqual(app.click((20, 80), opens=popup()), 'workspace')
        self.assertEqual(app.top_transient().name, 'picker')
        self.assertEqual(app.click((120, 80)), 'picker')
        self.assertEqual(app.effects, ['edit', 'choose'])
        self.assertEqual(app.top_transient().name, 'picker')

    def test_child_transient_exits_before_owner(self):
        app = Client()
        app.show(modal())
        app.show(popup(parent='confirm'))
        with self.assertRaises(ValueError):
            app.show(popup('unrelated'))
        self.assertEqual(app.escape(), 'picker')
        self.assertEqual(app.top_transient().name, 'confirm')
        self.assertEqual(app.click((30, 80)), 'confirm')
        self.assertEqual(app.effects, ['dismiss:picker'])

    def test_paint_and_native_chrome_do_not_steal_input(self):
        app = Client()
        app.show(tool())
        app.show(Layer('veil', Role.PAINT, (0, 0, 300, 200)))
        self.assertEqual(app.click((200, 80)), 'island')
        self.assertEqual(app.click((30, 80)), 'workspace')
        self.assertEqual(app.click((30, 12)), 'host')
        self.assertEqual(app.effects, ['adjust:island', 'edit'])


if __name__ == '__main__':
    unittest.main(verbosity=2)
