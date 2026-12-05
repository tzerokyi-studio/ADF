"""Three-scene technical explainer from explicit graph state, not a copied ECC asset."""
import json
import numpy as np
from pathlib import Path
from manim import Scene, Circle, Line, Text, VGroup, FadeOut, Create, WHITE, RED, GREEN, BLUE, BLACK, DOWN, UP, config

class ChainExplainer(Scene):
    def construct(self):
        assert config.frame_rate == 10
        assert (config.pixel_width,config.pixel_height)==(160,90)
        self.camera.background_color=BLACK
        positions={'source':(-4,0,0),'noise':(0,2,0),'target':(4,0,0)}
        nodes={}
        for name,pos in positions.items():
            color=RED if name=='noise' else GREEN if name=='target' else BLUE
            nodes[name]=Circle(radius=.65,stroke_width=0,fill_color=color,fill_opacity=1).move_to(np.array(pos,dtype=float))
        labels={n:Text(n,font_size=24,color=WHITE).next_to(o,direction=DOWN) for n,o in nodes.items()}
        old=Line(nodes['source'].get_center(),nodes['noise'].get_center(),color=RED,stroke_width=8)
        new=Line(nodes['source'].get_center(),nodes['target'].get_center(),color='#00ff00',stroke_width=24)
        title=Text('Route state',font_size=26).to_edge(UP)
        self.add(old,*nodes.values(),*labels.values(),title)
        self.wait(.5)
        self.play(FadeOut(VGroup(nodes['noise'],labels['noise'],old)),run_time=.5)
        self.wait(.5)
        self.play(Create(new),run_time=.5)
        self.bring_to_front(nodes['source'],nodes['target'])
        self.wait(.5)
        Path('scene-plan.json').write_text(json.dumps({
            'fps':10,'size':[160,90],'stages':[
                {'frame_interval':[0,5],'edges':[['source','noise']]},
                {'frame_interval':[10,15],'edges':[]},
                {'frame_interval':[20,25],'edges':[['source','target']]}
            ]},indent=2))
