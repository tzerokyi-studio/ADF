import unittest
from unittest.mock import patch

from structural_path import routes, continuity, recover, taster_preflight, guard_effect, contract_hash, resume_verification, mission_with_rust
from batch_plan import plan
from structural_path import advance, retirement_check, coverage_mission, rebase_reuse, route_conditions

REV = 'a' * 40
PAYLOAD = dict(source='REA', slice='', revision=None, reopen=False)
CHECKS = dict.fromkeys(('binding','authority','policy','resource_boundary','budget'), 'PASS')
REQUEST = dict(effect='preset.skill-taster:source-preflight', target='experiments/source-intake.json',
               revision=REV, scope='source-review', payload_sha256=contract_hash(PAYLOAD),
               mutates=False, cost=1)
GRANT = REQUEST | dict(status='allowed', source='fixture host grant')


class StructuralPathTests(unittest.TestCase):
    def test_conditional_cacher_handoffs(self):
        from capability_lookup import route_conditions
        key = 'continuity_checkpoint_needed'
        for name in ('cooker', 'skill-compliance',
                     'disher', 'parallel-coverage-proof', 'contract-first-coordination',
                     'staged-state-migration', 'rust-cross-platform', 'brand-discovery'):
            owner = 'preset.' + name
            facts = dict.fromkeys(route_conditions(owner)['conditions'], 'no')
            self.assertEqual(routes(owner, facts)['status'], 'DIRECT')
            selected = routes(owner, facts | {key:'yes'})
            self.assertEqual(selected['status'], 'READY')
            self.assertEqual([r['id'] for r in selected['candidates']], ['preset.context-handoff'])
            unknown = routes(owner, facts | {key:'unknown'})
            self.assertEqual(unknown['status'], 'UNKNOWN')
            self.assertEqual(unknown['candidates'], [])
            self.assertEqual(unknown['unresolved'], [key])
            self.assertNotIn('permission', selected)

    def test_bartender_routes_only_classified_missing_effects(self):
        owner = 'preset.intent-clarification'
        expected = {
            'decision_dependency_unclear': ['analyze.mission-path'],
            'local_behavior_fact_missing': ['observe.execution-path'],
            'external_mechanism_fact_missing': ['preset.discovery-research'],
            'decision_scope_map_missing': ['preset.project-entry'],
            'experience_evidence_needed': ['preset.design-alternatives'],
            'continuity_needed': ['preset.context-handoff'],
        }
        self.assertEqual(route_conditions(owner)['select'], expected)
        facts = dict.fromkeys(expected, 'no')
        self.assertEqual(routes(owner, facts)['status'], 'DIRECT')
        for condition, effect in expected.items():
            selected = routes(owner, facts | {condition: 'yes'})
            self.assertEqual(selected['status'], 'READY')
            self.assertEqual([row['id'] for row in selected['candidates']], effect)
        selected = routes(owner, facts | {'decision_dependency_unclear': 'yes',
                                          'local_behavior_fact_missing': 'unknown',
                                          'experience_evidence_needed': 'yes'})
        self.assertEqual(selected['status'], 'UNKNOWN')
        self.assertEqual(selected['unresolved'], ['local_behavior_fact_missing'])
        self.assertEqual([row['id'] for row in selected['candidates']],
                         ['analyze.mission-path', 'preset.design-alternatives'])
        self.assertEqual(routes(owner, {})['status'], 'UNKNOWN')
        with self.assertRaises(ValueError):
            routes(owner, facts | {'consent_granted': 'yes'})

    def test_guard(self):
        def check(request=REQUEST, grants=None, host=True, checks=None, budget=1):
            return guard_effect(request, [GRANT] if grants is None else grants,
                                host_allowed=host, prerequisites=CHECKS if checks is None else checks,
                                budget_remaining=budget)
        self.assertEqual(check(), 'ALLOWED')
        for field, value in [('target','other'),('scope','other'),('revision','b'*40),
                             ('payload_sha256','c'*64),('cost',2),('mutates',True)]:
            self.assertNotEqual(check(request=REQUEST | {field:value}), 'ALLOWED')
        self.assertEqual(check(host=False), 'DENIED')
        self.assertEqual(check(grants=[]), 'UNKNOWN')
        self.assertEqual(check(grants=[GRANT | {'cost':True}]), 'UNKNOWN')
        self.assertEqual(check(grants=[GRANT | {'mutates':0}]), 'UNKNOWN')
        self.assertEqual(check(grants=[GRANT, GRANT | {'status':'denied'}]), 'DENIED')
        self.assertEqual(check(budget=0), 'DENIED')
        self.assertEqual(check(checks={}), 'UNKNOWN')
        mutation = REQUEST | {'mutates':True}
        self.assertEqual(check(request=mutation, grants=[mutation | {'source':'test','status':'allowed'}]), 'UNKNOWN')

    def test_animation_production_conditionally_selects_existing_owners(self):
        owner = 'preset.animation-production'
        conditions = route_conditions(owner)['conditions']
        no = dict.fromkeys(conditions, 'no')
        def selected(facts, status='READY'):
            result = routes(owner, facts)
            self.assertEqual(result['status'], status)
            return [row['id'] for row in result['candidates']]
        self.assertEqual(selected(no | {'accepted_graph_render_needed':'yes',
                                        'actual_output_proof_needed':'yes'}),
                         ['media.animation.graph-render','preset.media-edit-proof'])
        self.assertEqual(selected(no | {'accepted_browser_scene_render_needed':'yes',
                                        'actual_output_proof_needed':'yes'}),
                         ['media.animation.scene-render','preset.media-edit-proof'])
        self.assertEqual(selected(no | {'local_english_voice_needed':'yes',
                                        'local_english_word_observation_needed':'yes',
                                        'accepted_browser_scene_render_needed':'yes',
                                        'separate_approved_audio_mux_needed':'yes',
                                        'actual_output_proof_needed':'yes'}),
                         ['media.speech.synthesize','media.speech.recognize',
                          'media.animation.scene-render','media.animation.audio-mux',
                          'preset.media-edit-proof'])
        self.assertEqual(selected(no, 'DIRECT'), [])
        self.assertEqual(selected({}, 'UNKNOWN'), [])
        with self.assertRaises(ValueError):
            routes(owner, no | {'unregistered_condition':'yes'})

    def test_project_entry(self):
        facts = dict(entries_unknown='no', behavior_boundary_unclear='yes',
                     relationship_unclear='no', next_effect_unclear='no', continuity_needed='no')
        result = routes('preset.project-entry', facts)
        self.assertEqual(result['status'], 'READY')
        self.assertEqual([r['id'] for r in result['candidates']], ['observe.execution-path'])
        self.assertEqual(routes('preset.project-entry', dict.fromkeys(facts,'no'))['status'], 'DIRECT')
        del facts['entries_unknown']
        self.assertEqual(routes('preset.project-entry', facts)['status'], 'UNKNOWN')

    def test_cacher(self):
        prior = dict(project='ADF',mission='m',target='main',revision=REV,scope='s',
                     observations={'ci':'queued','worktree':'clean'})
        now = prior | {'observations': {'ci':{'current':True,'identity':'passed','source':'actual run'}}}
        self.assertEqual(continuity(prior, now)['status'], 'REOBSERVE')
        self.assertEqual(continuity(prior, now)['missing'], ['worktree'])
        now['observations']['ci']['identity'] = 'queued'
        self.assertEqual(continuity(prior, now)['status'], 'UNKNOWN')
        now['observations']['worktree'] = dict(current=True,identity='clean',source='actual Git')
        self.assertEqual(continuity(prior, now)['status'], 'MATCHED')
        self.assertEqual(continuity(prior | {'observations':{}}, now)['status'], 'UNKNOWN')
        self.assertEqual(continuity(prior,now,required_observations=['ci','worktree','worker'])['missing'], ['worker'])
        self.assertEqual(continuity(prior, now | {'target':'candidate'})['status'], 'UNKNOWN')
        self.assertEqual(continuity(prior, now | {'revision':'b'*40})['status'], 'REOBSERVE')
        facts = dict.fromkeys(route_conditions('preset.context-handoff')['conditions'], 'no')
        facts['same_snapshot_checks_needed'] = 'yes'
        self.assertEqual([r['id'] for r in routes('preset.context-handoff', facts)['candidates']],
                         ['preset.resume-verification'])
        selected = routes('preset.context-handoff', facts | {'change_since_checkpoint':'yes'})
        self.assertEqual([r['id'] for r in selected['candidates']],
                         ['analyze.change-impact','preset.resume-verification'])
        local = routes('preset.context-handoff', facts | {'trusted_local_git_delta_needed':'yes'})
        self.assertIn('observe.git-delta',[r['id'] for r in local['candidates']])

    def test_cacher_operating_context_selects_only_missing_observations(self):
        owner = 'preset.context-handoff'
        conditions = route_conditions(owner)['conditions']
        no = dict.fromkeys(conditions, 'no')
        expected = (
            ('trusted_local_history_needed', 'observe.git-history'),
            ('trusted_local_branch_inventory_needed', 'observe.git-branches'),
            ('trusted_local_pinned_object_needed', 'observe.git-object'),
            ('remote_repository_observation_needed', 'observe.github-repository'),
            ('remote_pr_state_needed', 'observe.github-pr-state'),
            ('remote_actions_observation_needed', 'observe.github-actions'),
        )
        for condition, atom in expected:
            with self.subTest(condition=condition):
                selected = routes(owner, no | {condition:'yes'})
                self.assertEqual(selected['status'], 'READY')
                self.assertEqual([r['id'] for r in selected['candidates']], [atom])
                self.assertEqual(selected['unresolved'], [])
        selected = routes(owner, no | {'remote_actions_observation_needed':'yes',
                                        'remote_repository_observation_needed':'yes'})
        self.assertEqual([r['id'] for r in selected['candidates']],
                         ['observe.github-repository','observe.github-actions'])
        self.assertEqual(routes(owner,no)['status'], 'DIRECT')
        self.assertEqual(routes(owner,no)['candidates'], [])
        uncertain = routes(owner, {k:v for k,v in no.items()
                                   if k != 'remote_actions_observation_needed'})
        self.assertEqual(uncertain['status'], 'UNKNOWN')
        self.assertEqual(uncertain['unresolved'], ['remote_actions_observation_needed'])
        self.assertEqual(uncertain['candidates'], [])
        entry = 'preset.project-entry'
        facts = dict.fromkeys(route_conditions(entry)['conditions'], 'no')
        self.assertEqual([r['id'] for r in routes(entry, facts | {'continuity_needed':'yes'})['candidates']],
                         [owner])

    def test_recovery(self):
        opts = dict(progress=False,new_evidence=False,transient_retry_remaining=0,side_effect_unknown=False)
        self.assertEqual(recover('execution_error', **opts), 'STOP')
        self.assertEqual(recover('execution_error', **(opts | {'side_effect_unknown':True})), 'REOBSERVE_EFFECT')
        self.assertEqual(recover('fail', **(opts | {'new_evidence':True})), 'REPAIR')
        self.assertEqual(recover('permission_missing', **opts, repeated=False),'RESOLVE_AUTHORITY')
        self.assertEqual(recover('fail', **opts, repeated=False),'REPAIR')
        self.assertEqual(recover('fail', **(opts | {'transient_retry_remaining':1})),'STOP')
        self.assertEqual(recover('execution_error', **(opts | {'transient_retry_remaining':1})),'DIAGNOSE')

    def test_guarded_actual_taster(self):
        kwargs = dict(revision=REV,scope='source-review',trusted_grants=[GRANT],
                      host_allowed=True,prerequisites=CHECKS,budget_remaining=1)
        with patch('structural_path.source_lookup') as source:
            def no_read(_):
                self.fail('denied request read the ledger')
            self.assertFalse(taster_preflight(PAYLOAD, index_loader=no_read,
                                              **(kwargs | {'host_allowed':False}))['executed'])
            self.assertFalse(taster_preflight(PAYLOAD | {'source':'other'},
                                              index_loader=no_read, **kwargs)['executed'])
            source.assert_not_called()
        actual = taster_preflight(PAYLOAD, **kwargs)
        self.assertTrue(actual['executed'])
        self.assertEqual(actual['result']['source'], 'github.com/morluto/rea')
        self.assertEqual(actual['result']['decision_scope'], 'source-review')


    def test_direct_resume_connection(self):
        unit = dict(id='a', estimate_ms=10, depends_on=[], acceptance='actual observation',
                    reads=['source'], writes=[], footprint_complete=True, reuse_allowed=True)
        data = dict(schema='adf/batch-plan@1', budget_ms=30, units=[unit],
                    resume=dict(snapshot='a'*64, scope='fixture', evidence=[]))
        result = resume_verification(data, current_snapshot='a'*64, current_scope='fixture')
        self.assertEqual(result['result'], plan(data))
        self.assertEqual(result['ready'], ['a'])
        self.assertFalse(result['close_allowed'])
        proof = dict(unit='a', snapshot='a'*64, scope='fixture',
                     contract_sha256=result['result']['resume']['contract_sha256'],
                     verdict='PASS', source='fixture')
        data['resume']['evidence'] = [proof]
        self.assertTrue(resume_verification(data, current_snapshot='a'*64,
                                           current_scope='fixture')['close_allowed'])
        stale = resume_verification(data, current_snapshot='b'*64, current_scope='fixture')
        self.assertEqual(stale['status'], 'UNKNOWN')
        self.assertFalse(stale['close_allowed'])

    def test_actual_rust_owner_verdict_cannot_be_bypassed(self):
        facts = dict.fromkeys(('ui_change','rust_effect','capability_change',
                              'external_impact','preservation_claim'), 'no')
        mission = dict(schema='adf/mission-gate@1', revision=REV, scope='fixture',
                       policy_complete=True, scope_complete=True, facts=facts,
                       required=['mission.result'], evidence=[])
        def proof(gate, verdict='PASS'):
            return dict(gate=gate, revision=REV, scope='fixture',
                        verdict=verdict, source='fixture')
        mission['evidence'] = [proof('mission.result'), proof('inherited.rust')]
        rust = dict(schema='adf/rust-gate@1', revision=REV, scope='fixture',
                    policy_complete=True, change_set_complete=True, changed_paths=['src/lib.rs'],
                    rust_impact='no', phase='promotion', required=[], evidence=[])
        check = lambda: mission_with_rust(mission, rust, owner_source='actual owner evaluation')
        result = check()
        self.assertEqual(result['rust_owner']['rust_impact'], 'yes')
        self.assertFalse(result['mission']['close_allowed'])
        rust['evidence'] = [proof(g) for g in ('rust.fmt','rust.clippy','rust.test','rust.build')]
        self.assertTrue(check()['mission']['close_allowed'])
        mission['evidence'].append(proof('inherited.rust','FAIL'))
        self.assertEqual(check()['mission']['verdict'], 'FAIL')
        rust['scope'] = 'wrong'
        with self.assertRaises(ValueError):
            check()

    def test_lifecycle_connections_reuse_existing_owner_ids(self):
        from structural_path import ROOT
        from evidence_json import load
        for owner, filename in (('preset.cooker','cooker'), ('preset.disher','disher'),
                                ('preset.skill-compliance','skill-compliance'),
                                ('preset.parallel-coverage-proof','parallel-coverage-proof'),
                                ('preset.documentation-reconcile','documentation-reconcile'),
                                ('preset.internal-api-retirement','internal-api-retirement'),
                                ('preset.media-edit-proof','media-edit-proof'),
                                ('preset.literature-review','literature-review'),
                                ('preset.presentation-production','presentation-production')):
            contract = load(ROOT / 'presets' / (filename + '.json'))
            facts = dict.fromkeys((rule['when'] for rule in contract['rules']), 'no')
            self.assertEqual(routes(owner, facts)['status'], 'DIRECT')
            for rule in contract['rules']:
                result = routes(owner, facts | {rule['when']: 'yes'})
                self.assertEqual(result['status'], 'READY')
                self.assertEqual([r['id'] for r in result['candidates']], rule['select'])
                unknown = dict(facts)
                del unknown[rule['when']]
                self.assertEqual(routes(owner, unknown)['status'], 'UNKNOWN')
            self.assertNotIn('permission', routes(owner, facts))


    def test_advance_binds_unmet_effect_and_preserves_scope(self):
        facts = dict.fromkeys(('ui_change','rust_effect','capability_change',
                              'external_impact','preservation_claim'), 'no')
        record = dict(schema='adf/mission-gate@1', revision=REV, scope='source-review',
                      policy_complete=True, scope_complete=True, facts=facts,
                      required=['observe','later'], evidence=[])
        request = REQUEST | {'effect':'analyze.batch-plan'}
        grant = request | {'status':'allowed','source':'fixture host grant'}
        offer = dict(gate='later', request=request, payload=PAYLOAD, depends_on=['observe'],
                     grants=[grant], host_allowed=True, prerequisites=CHECKS, budget_remaining=1)
        self.assertEqual(advance(record,[offer])['decision'],'STOP')
        record['evidence'].append(dict(gate='observe', revision=REV, scope='source-review',
                                       verdict='PASS', source='fixture'))
        self.assertEqual(advance(record,[offer])['next']['entry']['id'], 'analyze.batch-plan')
        self.assertEqual(advance(record,[offer | {'host_allowed':False}])['decision'],'STOP')
        self.assertEqual(advance(record,[offer | {'payload':{'changed':True}}])['decision'],'STOP')
        self.assertEqual(advance(record,[offer | {'budget_remaining':0}])['decision'],'STOP')
        record['scope_complete'] = False
        self.assertEqual(advance(record,[offer],scope_ready=True)['decision'],'RESOLVE_SCOPE')
        record['scope_complete'] = True
        record['evidence'].append(dict(gate='later', revision=REV, scope='source-review',
                                       verdict='PASS', source='fixture'))
        result = advance(record,[offer])
        self.assertEqual(result['decision'],'CLOSE')
        self.assertIsNone(result['next'])

    def test_inherited_design_precedes_bound_ui_mutation_without_global_stage(self):
        facts = dict.fromkeys(('ui_change','rust_effect','capability_change',
                              'external_impact','preservation_claim'), 'no')
        facts['ui_change'] = 'yes'
        record = dict(schema='adf/mission-gate@1', revision=REV, scope='source-review',
                      policy_complete=True, scope_complete=True, facts=facts,
                      required=['backend'], evidence=[])
        def offer(gate, effect, mutates):
            request = REQUEST | {'effect':effect, 'mutates':mutates}
            checks = CHECKS | ({'conditional_write':'PASS'} if mutates else {})
            return dict(gate=gate, request=request, payload=PAYLOAD, depends_on=[],
                        grants=[request | {'status':'allowed','source':'fixture'}],
                        host_allowed=True, prerequisites=checks, budget_remaining=1)
        design = offer('inherited.ui.design','tzaim.design-contract',False)
        build = offer('inherited.ui','tzaim.rust-components',True)
        backend = offer('backend','transform.github-remote-change',True)
        result = advance(record,[build,design])
        self.assertEqual(result['next']['gate'],'inherited.ui.design')
        self.assertEqual(next(r for r in result['blocked'] if r['gate']=='inherited.ui')['conditions'],
                         ['inherited.ui.design'])
        self.assertEqual(advance(record,[build,backend])['next']['gate'],'backend')
        self.assertEqual(advance(record,[offer('inherited.ui','verify.tzaim-geometry',False)])['next']['gate'],
                         'inherited.ui')
        record['evidence'].append(dict(gate='inherited.ui.design',revision='b'*40,
                                       scope=record['scope'],verdict='PASS',source='fixture'))
        self.assertEqual(advance(record,[build])['decision'],'STOP')
        record['evidence'].append(record['evidence'][0] | {'revision':REV})
        self.assertEqual(advance(record,[build,design])['next']['gate'],'inherited.ui')
        self.assertIsNone(advance(record,[build | {'host_allowed':False}])['next'])
        only = record | {'facts':facts | {'ui_change':'no'}, 'required':['inherited.ui.design'], 'evidence':[]}
        self.assertEqual(advance(only,[])['blocked'][0]['owner'],
                         'packages/tzaim/design/CONTRACT.md#design-entry-and-obligation-disposition')
        self.assertEqual(advance(only | {'evidence':[record['evidence'][-1]]},[])['decision'],'CLOSE')

    def test_advance_returns_missing_owner_and_dependency_without_inventing_authority(self):
        facts = dict.fromkeys(('ui_change','rust_effect','capability_change',
                              'external_impact','preservation_claim'),'no')
        facts['rust_effect']='yes'
        record=dict(schema='adf/mission-gate@1', revision=REV, scope='source-review',
                    policy_complete=True, scope_complete=True, facts=facts,
                    required=['observe','later'], evidence=[])
        request=REQUEST | {'effect':'analyze.batch-plan'}
        offer=dict(gate='later',request=request,payload=PAYLOAD,depends_on=['observe'],
                   grants=[request | {'status':'allowed','source':'fixture'}],
                   host_allowed=True,prerequisites=CHECKS,budget_remaining=1)
        result=advance(record,[offer])
        self.assertEqual(result['decision'],'STOP')
        self.assertIsNone(result['next'])
        blocked={r['gate']:r for r in result['blocked']}
        self.assertEqual(blocked['later']['conditions'],['observe'])
        self.assertEqual(blocked['observe']['reason'],'missing owner offer')
        self.assertEqual(blocked['inherited.rust']['owner'],'tools/verify/RUST_GATE.md')
        self.assertEqual(blocked['inherited.rust']['verdict'],'UNKNOWN')
        from unittest.mock import patch
        with patch('structural_path.read_catalog',side_effect=AssertionError('unneeded lookup')):
            self.assertEqual(advance(record,[])['decision'],'STOP')

    def test_retirement_requires_fixed_owner_obligations(self):
        from structural_path import ROOT
        from evidence_json import load
        conditions = load(ROOT / 'presets/disher.json')['retirement_conditions']
        facts = dict.fromkeys(('ui_change','rust_effect','capability_change',
                              'external_impact','preservation_claim'), 'no')
        record = dict(schema='adf/mission-gate@1', revision=REV, scope='retirement fixture',
                      policy_complete=True, scope_complete=True, facts=facts,
                      required=[], evidence=[])
        check = lambda phase='before': retirement_check(record,phase=phase)
        self.assertFalse(check()['eligible'])
        for gate in conditions['before']:
            record['evidence'].append(dict(gate=gate, revision=REV, scope=record['scope'],
                                           verdict='PASS', source='fixture'))
        self.assertTrue(check()['eligible'])
        self.assertFalse(check('after')['eligible'])
        for gate in conditions['after']:
            record['evidence'].append(dict(gate=gate, revision=REV, scope=record['scope'],
                                           verdict='PASS', source='fixture'))
        self.assertTrue(check('after')['eligible'])
        record['evidence'].append(record['evidence'][0] | {'verdict':'FAIL'})
        self.assertEqual(check('after')['verdict'],'FAIL')
        record['revision'] = 'b'*40
        self.assertFalse(check('after')['eligible'])

    def test_coverage_parent_binding_and_unrelated_obligations(self):
        unit = dict(id='a', estimate_ms=10, depends_on=[], acceptance='observed',
                    reads=['source'], writes=[], footprint_complete=True, reuse_allowed=True)
        record = dict(schema='adf/batch-plan@1', budget_ms=30, units=[unit],
                      resume=dict(snapshot='a'*64,scope='coverage',evidence=[]))
        digest = plan(record)['resume']['contract_sha256']
        mission = dict(schema='adf/mission-gate@1',revision=REV,scope='coverage',
                       policy_complete=True,scope_complete=True,
                       facts=dict.fromkeys(('ui_change','rust_effect','capability_change',
                                            'external_impact','preservation_claim'),'no'),
                       required=['coverage','delivery'],evidence=[])
        def check(**changes):
            return coverage_mission(mission,record,**(dict(gate='coverage',
                expected_contract_sha256=digest,current_revision=REV,current_snapshot='a'*64,
                owner_source='fixture owner') | changes))
        self.assertEqual(check()['coverage_verdict'],'UNKNOWN')
        record['resume']['evidence'] = [dict(unit='a',snapshot='a'*64,scope='coverage',
            contract_sha256=digest,verdict='PASS',source='fixture')]
        self.assertEqual(check()['coverage_verdict'],'PASS')
        self.assertFalse(check()['mission']['close_allowed'])
        self.assertEqual(check(current_snapshot='b'*64)['coverage_verdict'],'UNKNOWN')
        self.assertEqual(check(expected_contract_sha256='b'*64)['coverage_verdict'],'UNKNOWN')
        self.assertIsNone(check(current_revision='b'*40)['mission'])
        with self.assertRaises(ValueError):
            check(gate='inherited.rust')
        mission['evidence'].append(dict(gate='delivery',revision=REV,scope='coverage',
                                       verdict='PASS',source='fixture'))
        self.assertTrue(check()['mission']['close_allowed'])
        record['resume']['evidence'][0]['verdict'] = 'FAIL'
        mission['evidence'].append(dict(gate='coverage',revision=REV,scope='coverage',
                                       verdict='PASS',source='stale assertion'))
        self.assertEqual(check()['mission']['verdict'],'FAIL')

    def test_rebase_identity_and_policy_boundaries(self):
        prior = dict(condition='same property',subject='project',scope='approved',
                     source='old observation',revision='a'*40,kind='immutable-subject',
                     verdict='PASS',entries={'dependency':'b'*64},
                     **dict.fromkeys(('contract_sha256','method_sha256','environment_sha256',
                                      'inputs_sha256'),'c'*64))
        current = prior | {'revision':'b'*40,'source':'new observation'}
        def check(new=current, old=prior, **kwargs):
            return rebase_reuse(old,new,**(dict(reuse_allowed=True,footprint_complete=True,
                                               same_patch=True) | kwargs))
        self.assertTrue(check()['eligible'])
        for key in ('contract_sha256','method_sha256','environment_sha256','inputs_sha256'):
            self.assertFalse(check(current | {key:'d'*64})['eligible'])
        self.assertFalse(check(current | {'entries':{}})['eligible'])
        self.assertFalse(check(current | {'entries':{'dependency':'e'*64}})['eligible'])
        self.assertFalse(check(current | {'kind':'live-ci'})['eligible'])
        self.assertFalse(check(old=prior | {'verdict':'UNKNOWN'})['eligible'])
        for key in ('reuse_allowed','footprint_complete','same_patch'):
            self.assertFalse(check(**{key:False})['eligible'])

    def test_scoped_taster_selection_and_conditions(self):
        from structural_path import ROOT
        from evidence_json import load
        facts = dict.fromkeys(('ui_change','rust_effect','capability_change',
                               'external_impact','preservation_claim'),'no')
        record = dict(schema='adf/mission-gate@1',revision=REV,scope='source-review',
                      policy_complete=True,scope_complete=True,facts=facts,
                      required=['source.lookup'],evidence=[])
        offer = dict(gate='source.lookup',request=REQUEST,payload=PAYLOAD,depends_on=[],
                     grants=[GRANT],host_allowed=True,prerequisites=CHECKS,budget_remaining=1)
        selected = advance(record,[offer])
        self.assertEqual(selected['decision'],'ADVANCE')
        self.assertEqual(selected['next']['adapter']['effect_id'],REQUEST['effect'])
        bad = REQUEST | {'effect':'preset.skill-taster:other'}
        self.assertEqual(advance(record,[offer | {'request':bad,
                          'grants':[bad | {'source':'test','status':'allowed'}]}])['decision'],'STOP')
        for owner in ('preset.project-entry','preset.cooker','preset.disher'):
            actual = route_conditions(owner)
            self.assertEqual(actual['owner'],owner)
            self.assertTrue(actual['conditions'])
            self.assertNotIn('candidates',actual)
        owner = 'preset.skill-taster'
        condition = 'owner_disposition_contested_or_critique_requested'
        checkpoint = 'intake_closeout_checkpoint_needed'
        inspect = 'intake_coverage_inspection_needed'
        self.assertEqual(route_conditions(owner)['select'],
                         {condition:['preset.critic'], inspect:['preset.skill-compliance'],
                          checkpoint:['preset.context-handoff']})
        for facts, expected in (
            ({condition:'yes', inspect:'no', checkpoint:'no'}, ['preset.critic']),
            ({condition:'no', inspect:'yes', checkpoint:'no'}, ['preset.skill-compliance']),
            ({condition:'no', inspect:'no', checkpoint:'yes'}, ['preset.context-handoff']),
            ({condition:'yes', inspect:'yes', checkpoint:'yes'}, ['preset.critic','preset.skill-compliance','preset.context-handoff']),
            ({condition:'no', inspect:'no', checkpoint:'no'}, []),
        ):
            chosen = routes(owner, facts)
            self.assertEqual(chosen['status'], 'READY' if expected else 'DIRECT')
            self.assertEqual([row['id'] for row in chosen['candidates']], expected)
        for facts in ({condition:'no', inspect:'no', checkpoint:'unknown'}, {condition:'no'}, {}):
            actual = routes(owner, facts)
            self.assertEqual(actual['status'], 'UNKNOWN')
            self.assertIn(checkpoint, actual['unresolved'])
        inspector = 'preset.skill-compliance'
        facts = dict.fromkeys(route_conditions(inspector)['conditions'],'no')
        facts['intake_coverage_unresolved'] = 'yes'
        self.assertEqual([r['id'] for r in routes(inspector,facts)['candidates']],
                         ['analyze.subject-map','verify.mission-obligations'])
        facts['intake_admission_claim_needs_check'] = 'yes'
        self.assertEqual([r['id'] for r in routes(inspector,facts)['candidates']],
                         ['analyze.subject-map','verify.mission-obligations','verify.intake-admission'])

    def test_route_conditions_cli_returns_only_selected_keys(self):
        import json
        import subprocess
        import sys
        from structural_path import ROOT
        run = subprocess.run([sys.executable,str(ROOT/'tools/analyze/structural_path.py'),
                              'preset.context-handoff','--conditions'],
                             capture_output=True,text=True,check=True)
        result = json.loads(run.stdout)
        self.assertEqual(result,route_conditions('preset.context-handoff') | {'status':'FOUND'})
        self.assertNotIn('candidates',result)

    def test_inlined_edges_preserve_previous_owner_selection_without_extra_read(self):
        from capability_lookup import read_catalog, route_contract
        catalog = read_catalog()
        for owner, condition, effect in (
            ('preset.adaptive-data-monitor', 'declared_bounded_enrichment_batches_need_planning', 'analyze.batch-plan'),
            ('preset.blast-radius-proof', 'change_impact_unresolved', 'analyze.change-impact'),
            ('preset.browser-runtime-proof', 'applicable_telemetry_evidence_needed', 'preset.telemetry-proof'),
            ('preset.knowledge-reconciliation', 'existing_record_recall_or_current_identity_needed', 'preset.context-handoff'),
            ('preset.lead-intelligence', 'source_voice_effect_needed', 'preset.source-voice-adaptation'),
            ('preset.network-review', 'candidate_or_bridge_evidence_needed', 'preset.lead-intelligence'),
            ('preset.notification-consolidation', 'applicable_queue_provider_proof_needed', 'preset.queue-delivery-proof'),
            ('preset.return-reconciliation', 'relevant_transit_custody_exception', 'preset.logistics-exception-reconciliation'),
            ('preset.shortcut-debt', 'quantitative_claim_needs_proof', 'preset.measured-improvement'),
            ('preset.source-voice-adaptation', 'consequential_factual_preservation_check_needed', 'preset.documentation-reconcile'),
            ('preset.spec-scope', 'declared_unit_order_needs_check', 'analyze.batch-plan'),
            ('preset.verification-provider-proof', 'checker_negative_control_needed', 'preset.verifier-sensitivity'),
        ):
            with self.subTest(owner=owner), patch('capability_lookup.load',
                                                  side_effect=AssertionError('extra route read')):
                self.assertEqual(catalog[owner]['route'], {'when':condition,'select':[effect]})
                self.assertEqual(route_conditions(owner, catalog=catalog)['select'], {condition:[effect]})
                self.assertEqual(routes(owner, {condition:'no'}, catalog=catalog)['status'], 'DIRECT')
                self.assertEqual(routes(owner, {condition:'unknown'}, catalog=catalog)['status'], 'UNKNOWN')
                self.assertEqual(routes(owner, {}, catalog=catalog)['status'], 'UNKNOWN')
                selected = routes(owner, {condition:'yes'}, catalog=catalog)
                self.assertEqual(selected['status'], 'READY')
                self.assertEqual([row['id'] for row in selected['candidates']], [effect])
                with self.assertRaises(ValueError):
                    routes(owner, {'wrong_condition':'yes'}, catalog=catalog)
                invalid = catalog | {owner: catalog[owner] | {'route': {'when':condition,'select':['missing.effect']}}}
                with self.assertRaises(ValueError):
                    route_contract(owner, catalog=invalid)

    def test_all_registered_route_quarks(self):
        from structural_path import ROOT, read_catalog
        from evidence_json import load
        catalog = read_catalog()
        for owner, row in catalog.items():
            if 'route' not in row:
                continue
            route = row['route']
            rules = [route] if isinstance(route, dict) else load(ROOT / route)['rules']
            facts = dict.fromkeys((rule['when'] for rule in rules),'no')
            with self.subTest(owner=owner):
                self.assertEqual(routes(owner,facts)['status'],'DIRECT')
                for rule in rules:
                    selected = routes(owner,facts | {rule['when']:'yes'})
                    self.assertEqual([r['id'] for r in selected['candidates']],rule['select'])
                    self.assertEqual(selected['status'],'READY')
                self.assertEqual(routes(owner,{} )['status'],'UNKNOWN')


if __name__ == '__main__':
    unittest.main()
