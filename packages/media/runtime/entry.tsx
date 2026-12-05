import React from 'react';
import {AbsoluteFill, Composition, Sequence, registerRoot, spring, useCurrentFrame, useVideoConfig} from 'remotion';

const Layer = () => {
  const frame = useCurrentFrame();
  const {fps} = useVideoConfig();
  const width = Math.round(16 + 32 * spring({frame, fps, config: {damping: 20, stiffness: 100}}));
  return <div style={{position:'absolute',left:8,top:8,width,height:16,backgroundColor:'white'}} />;
};

const Scene = ({start}: {start: number}) => {
  const frame = useCurrentFrame();
  return <AbsoluteFill style={{backgroundColor: frame < 6 ? '#ff0000' : '#0000ff'}}>
    <Sequence from={start} durationInFrames={4}><Layer /></Sequence>
  </AbsoluteFill>;
};

import {ExtraCompositions} from './extensions';
import {MediaCompositions} from './media';
import {DetailCompositions} from './detail';
import {ResidualCompositions} from './residual';
import {ScopeCompositions} from './scope';

const Root = () => <><Composition id="MediaProof" component={Scene} fps={10}
  width={96} height={64} durationInFrames={1} defaultProps={{start:2}}
  calculateMetadata={({props}) => ({durationInFrames:12,props})} /><ExtraCompositions /><MediaCompositions /><DetailCompositions /><ResidualCompositions /><ScopeCompositions /></>;
registerRoot(Root);
