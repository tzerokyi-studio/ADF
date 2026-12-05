import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from source_intake import ROOT, load, lookup

TOOL = Path(__file__).with_name('source_intake.py')


class SourceIntakeTests(unittest.TestCase):
    def check(self, source, expected, *args):
        p = subprocess.run([sys.executable, str(TOOL), source, *args],
                           capture_output=True, text=True, check=False)
        data = json.loads(p.stdout)
        self.assertEqual((p.returncode, data['decision']), (3 if expected == 'UNKNOWN' else 0, expected))
        self.assertEqual(data['decision_scope'], 'source-review')
        return data

    def test_pinned_host_requires_exact_revision_and_default_owner(self):
        for args in (['--adf-revision','f'*40],['--adf-revision','main'],
                     ['--adf-revision','f'*40,'--index','other.json']):
            p = subprocess.run([sys.executable,str(TOOL),'리모션',*args],
                               capture_output=True,text=True)
            result=json.loads(p.stdout)
            self.assertEqual(p.returncode,3)
            self.assertEqual(result['status'],'UNKNOWN')
            self.assertIsNot(result.get('executed'),True)

    def test_closed(self):
        for s in ('Addy', 'PSTACK', '짜임', 'https://github.com/ADDYOSMANI/agent-skills.git',
                  'https://github.com/cursor/plugins/tree/main/pstack',
                  'git@github.com:example-org/ui-kit.git'):
            with self.subTest(source=s):
                self.assertIn('receipt', self.check(s, 'SKIP'))

    def test_scope(self):
        self.check('https://github.com/cursor/plugins', 'NEW')
        self.check('https://github.com/other/agent-skills', 'NEW')
        self.check('https://github.com/cursor/plugins/tree/main/pstack/skills/tdd', 'SKIP')
        self.check('https://github.com/cursor/plugins', 'SKIP', '--slice', 'pstack/skills/tdd')
        self.check('pstack', 'UNKNOWN', '--slice', 'skills/new-skill')
        self.check('addy', 'SKIP', '--slice', 'skills/test-driven-development/SKILL.md')
        self.check('https://github.com/cursor/plugins/tree/main/other', 'NEW')
        self.check('addy', 'UNKNOWN', '--slice', 'unreviewed')
        self.check('tzaim', 'UNKNOWN', '--slice', 'src/components')

    def test_rustify_selective_closeout(self):
        self.check('rustify', 'SKIP')
        self.check('rustify', 'SKIP', '--slice', 'crates/rustify-oracle/src/execution.rs')
        self.check('rustify', 'UNKNOWN', '--slice', 'vendor/rust-anything/src/profile.rs')
        self.check('rustify', 'DELTA', '--reopen', '--slice', 'vendor/rust-anything/src/profile.rs')
        self.check('https://github.com/example-org/translator/tree/082ea099a945429dd41163df117220f73925bcd4', 'UNKNOWN')

    def test_partial(self):
        self.check('spec kit', 'UNKNOWN')
        self.check('spec-kit', 'SKIP', '--slice', 'templates/commands/analyze.md')
        self.check('spec-kit', 'DELTA', '--slice', 'docs/new.md')

    def test_skills_selective_intake(self):
        self.check('skills', 'UNKNOWN')
        row = self.check('skills', 'SKIP', '--slice', 'skills/anonymity-preflight')
        self.assertEqual(row['receipt'], 'experiments/skills-intake.md')
        self.check('skills', 'SKIP', '--slice', 'skills/anonymity-preflight/SKILL.md')
        self.check('skills', 'SKIP', '--slice', 'skills/binary-size')
        self.check('skills', 'SKIP', '--slice', 'skills/binary-size/SKILL.md')
        self.check('skills', 'SKIP', '--slice', 'skills/runtime-performance')
        self.check('skills', 'SKIP', '--slice', 'skills/runtime-performance/SKILL.md')
        self.check('skills', 'SKIP', '--slice', 'skills/rust-cross-platform')
        self.check('skills', 'SKIP', '--slice', 'skills/rust-cross-platform/SKILL.md')
        self.check('skills', 'DELTA', '--slice', 'skills/rust-cross-platform/references/windows-build.md')
        self.check('skills', 'SKIP', '--slice', 'skills/interaction-legibility')
        self.check('skills', 'SKIP', '--slice', 'skills/interaction-legibility/SKILL.md')
        self.check('skills', 'SKIP', '--slice', 'skills/discovery-research')
        self.check('skills', 'SKIP', '--slice', 'skills/discovery-research/SKILL.md')
        self.check('skills', 'DELTA', '--slice', 'skills/game-design')
        self.check('https://github.com/example-org/skills-pack/blob/7ee84ba0b4b7a17f58da986ff9cfd1159660770b/skills/anonymity-preflight/SKILL.md', 'SKIP')

    def test_ecc_macro_entry_pilot(self):
        self.check('https://github.com/affaan-m/ECC', 'UNKNOWN')
        covered = ('skills/codebase-onboarding/SKILL.md',
                   'skills/blueprint/SKILL.md',
                   'agents/code-explorer.md',
                   'commands/update-codemaps.md',
                   'skills/skill-stocktake/SKILL.md')
        for path in covered:
            with self.subTest(path=path):
                row = self.check('ecc', 'SKIP', '--slice', path)
                self.assertEqual(row['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        self.check('ecc', 'DELTA', '--slice', 'skills/skill-stocktake/scripts/scan.sh')
        index = load(ROOT / 'experiments' / 'source-intake.json')
        for path in ('skills/growth-log/SKILL.md',
                     'skills/investor-materials/SKILL.md',
                     'skills/investor-outreach/SKILL.md',
                     'skills/lead-intelligence/SKILL.md',
                     'skills/social-graph-ranker/SKILL.md'):
            with self.subTest(fifty_fourth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['decision_scope'], 'source-review')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/defi-amm-security/SKILL.md',
                     'skills/llm-trading-agent-security/SKILL.md',
                     'skills/osint-investigation/SKILL.md',
                     'skills/prediction-market-oracle-research/SKILL.md',
                     'skills/prediction-market-risk-review/SKILL.md',
                     'skills/security-bounty-hunter/SKILL.md',
                     'skills/web-perimeter-owasp-2025-audit/SKILL.md'):
            with self.subTest(fifty_third_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['decision_scope'], 'source-review')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/agent-payment-x402/SKILL.md',
                     'skills/roundhouse-x402/SKILL.md',
                     'skills/customer-billing-ops/SKILL.md',
                     'skills/finance-billing-ops/SKILL.md',
                     'skills/customs-trade-compliance/SKILL.md',
                     'skills/energy-procurement/SKILL.md'):
            with self.subTest(fifty_second_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['decision_scope'], 'source-review')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('agents/seo-specialist.md',
                     'skills/seo/SKILL.md',
                     'skills/content-engine/SKILL.md',
                     'skills/crosspost/SKILL.md',
                     'skills/social-publisher/SKILL.md',
                     'skills/x-api/SKILL.md'):
            with self.subTest(fifty_first_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['decision_scope'], 'source-review')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('agents/marketing-agent.md',
                     'commands/marketing-campaign.md',
                     'skills/marketing-campaign/SKILL.md',
                     'skills/brand-discovery/SKILL.md',
                     'skills/brand-voice/SKILL.md',
                     'skills/article-writing/SKILL.md'):
            with self.subTest(fiftieth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['decision_scope'], 'source-review')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/esign-field-placement/SKILL.md',
                     'skills/nutrient-document-processing/SKILL.md',
                     'skills/master-agreement-generator/SKILL.md',
                     'skills/visa-doc-translate/SKILL.md'):
            with self.subTest(forty_ninth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['decision_scope'], 'source-review')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/healthcare-eval-harness/SKILL.md',
                     'skills/healthcare-phi-compliance/SKILL.md',
                     'skills/hipaa-compliance/SKILL.md',
                     'agents/healthcare-reviewer.md',
                     'skills/healthcare-emr-patterns/SKILL.md',
                     'skills/healthcare-cdss-patterns/SKILL.md'):
            with self.subTest(forty_eighth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['decision_scope'], 'source-review')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/evm-token-decimals/SKILL.md',
                     'skills/nodejs-keccak256/SKILL.md'):
            with self.subTest(forty_seventh_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['decision_scope'], 'source-review')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/inventory-demand-planning/SKILL.md',
                     'skills/production-scheduling/SKILL.md',
                     'skills/quality-nonconformance/SKILL.md',
                     'skills/logistics-exception-management/SKILL.md',
                     'skills/returns-reverse-logistics/SKILL.md',
                     'skills/carrier-relationship-management/SKILL.md'):
            with self.subTest(forty_sixth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/fal-ai-media/SKILL.md',
                     'skills/manim-video/SKILL.md',
                     'skills/short-video-distribution/SKILL.md',
                     'skills/tasteforge-video/SKILL.md',
                     'skills/video-editing/SKILL.md',
                     'skills/videodb/SKILL.md'):
            with self.subTest(forty_fifth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/taste/SKILL.md',
                     'skills/taste-distillation/SKILL.md',
                     'skills/taste-application/SKILL.md',
                     'skills/dashboard-builder/SKILL.md',
                     'skills/frontend-slides/SKILL.md',
                     'skills/ios-icon-gen/SKILL.md'):
            with self.subTest(forty_fourth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/competitive-platform-analysis/SKILL.md',
                     'skills/competitive-report-structure/SKILL.md',
                     'skills/market-research/SKILL.md',
                     'skills/scientific-db-openalex-database/SKILL.md',
                     'skills/scientific-db-pubmed-database/SKILL.md',
                     'skills/scientific-db-uspto-database/SKILL.md',
                     'skills/scientific-pkg-gget/SKILL.md',
                     'skills/scientific-thinking-literature-review/SKILL.md',
                     'skills/scientific-thinking-scholar-evaluation/SKILL.md'):
            with self.subTest(forty_third_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        self.assertEqual(lookup(index, 'ecc', 'skills/lead-intelligence/agents/mutual-mapper.md')['decision'], 'DELTA')
        for path in ('agents/mle-reviewer.md',
                     'agents/rag-pipeline-reviewer.md',
                     'skills/ml-adoption-playbook/SKILL.md',
                     'skills/mle-workflow/SKILL.md',
                     'skills/pytorch-patterns/SKILL.md',
                     'skills/recsys-pipeline-architect/SKILL.md',
                     'skills/foundation-models-on-device/SKILL.md',
                     'skills/exa-search/SKILL.md',
                     'skills/data-scraper-agent/SKILL.md',
                     'skills/ito-baskets/SKILL.md',
                     'skills/ito-compute/SKILL.md',
                     'skills/ito-inference/SKILL.md',
                     'skills/ito-training/SKILL.md'):
            with self.subTest(forty_second_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/bun-runtime/SKILL.md',
                     'skills/cpp-coding-standards/SKILL.md',
                     'skills/dotnet-patterns/SKILL.md',
                     'skills/golang-patterns/SKILL.md',
                     'skills/java-coding-standards/SKILL.md',
                     'skills/kotlin-ktor-patterns/SKILL.md',
                     'skills/kotlin-patterns/SKILL.md',
                     'skills/perl-patterns/SKILL.md',
                     'skills/perl-security/SKILL.md',
                     'skills/perl-testing/SKILL.md',
                     'skills/python-patterns/SKILL.md',
                     'skills/typescript-patterns/SKILL.md',
                     'skills/tinystruct-patterns/SKILL.md'):
            with self.subTest(forty_first_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('commands/astra-review.md',
                     'commands/plan-canvas.md',
                     'commands/plan-prd.md',
                     'commands/prp-prd.md',
                     'skills/plan-canvas/SKILL.md',
                     'skills/ralphinho-rfc-pipeline/SKILL.md',
                     'skills/nasiko-control-plane/SKILL.md',
                     'skills/nanoclaw-repl/SKILL.md',
                     'skills/openclaw-persona-forge/SKILL.md',
                     'skills/leanrea/SKILL.md'):
            with self.subTest(fortieth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('agents/opensource-forker.md',
                     'agents/opensource-packager.md',
                     'agents/opensource-sanitizer.md',
                     'skills/opensource-pipeline/SKILL.md',
                     'skills/generating-python-installer/SKILL.md',
                     'skills/laravel-plugin-discovery/SKILL.md',
                     'skills/plankton-code-quality/SKILL.md',
                     'skills/ck/SKILL.md'):
            with self.subTest(thirty_ninth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('commands/auto-update.md',
                     'commands/cost-report.md',
                     'commands/ecc-guide.md',
                     'commands/token-card.md',
                     'skills/configure-ecc/SKILL.md',
                     'skills/ecc-contribution-review/SKILL.md',
                     'skills/ecc-guide/SKILL.md',
                     'skills/ecc-recipes/SKILL.md',
                     'skills/ecc-tools-cost-audit/SKILL.md',
                     'skills/token-card/SKILL.md',
                     'skills/deepseek-harness-setup/SKILL.md',
                     'skills/hermes-imports/SKILL.md'):
            with self.subTest(thirty_eighth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/api-connector-builder/SKILL.md',
                     'skills/mcp-server-patterns/SKILL.md',
                     'skills/codehealth-mcp/SKILL.md',
                     'skills/email-ops/SKILL.md',
                     'skills/google-workspace-ops/SKILL.md',
                     'skills/messages-ops/SKILL.md',
                     'skills/unified-notifications-ops/SKILL.md',
                     'skills/counterparty-channel-discipline/SKILL.md',
                     'skills/jira-integration/SKILL.md',
                     'commands/jira.md',
                     'skills/mailtrap-email-integration/SKILL.md',
                     'skills/connections-optimizer/SKILL.md'):
            with self.subTest(thirty_seventh_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('agents/django-reviewer.md',
                     'agents/fastapi-reviewer.md',
                     'commands/fastapi-review.md',
                     'skills/django-tdd/SKILL.md',
                     'skills/django-verification/SKILL.md',
                     'skills/laravel-tdd/SKILL.md',
                     'skills/laravel-verification/SKILL.md',
                     'skills/quarkus-tdd/SKILL.md',
                     'skills/quarkus-verification/SKILL.md',
                     'skills/springboot-tdd/SKILL.md',
                     'skills/springboot-verification/SKILL.md'):
            with self.subTest(thirty_sixth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('agents/flutter-reviewer.md',
                     'agents/react-reviewer.md',
                     'agents/vue-reviewer.md',
                     'agents/gdscript-reviewer.md',
                     'commands/flutter-review.md',
                     'commands/flutter-test.md',
                     'commands/react-review.md',
                     'commands/react-test.md',
                     'commands/vue-review.md',
                     'skills/flutter-dart-code-review/SKILL.md',
                     'skills/godot-patterns/SKILL.md',
                     'skills/godot-testing/SKILL.md'):
            with self.subTest(thirty_fifth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/frontend-patterns/SKILL.md',
                     'skills/react-patterns/SKILL.md',
                     'skills/react-performance/SKILL.md',
                     'skills/react-native-patterns/SKILL.md',
                     'skills/vue-patterns/SKILL.md',
                     'skills/nuxt4-patterns/SKILL.md',
                     'skills/angular-developer/SKILL.md',
                     'skills/vite-patterns/SKILL.md',
                     'skills/nextjs-turbopack/SKILL.md',
                     'skills/android-clean-architecture/SKILL.md',
                     'skills/compose-multiplatform-patterns/SKILL.md',
                     'skills/dart-flutter-patterns/SKILL.md',
                     'skills/swiftui-patterns/SKILL.md',
                     'skills/ui-to-vue/SKILL.md',
                     'agents/e2e-runner.md'):
            with self.subTest(thirty_fourth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('agents/cpp-build-resolver.md',
                     'agents/dart-build-resolver.md',
                     'agents/django-build-resolver.md',
                     'agents/go-build-resolver.md',
                     'agents/java-build-resolver.md',
                     'agents/kotlin-build-resolver.md',
                     'agents/pytorch-build-resolver.md',
                     'agents/react-build-resolver.md',
                     'agents/swift-build-resolver.md',
                     'agents/harmonyos-app-resolver.md',
                     'commands/cpp-build.md',
                     'commands/flutter-build.md',
                     'commands/go-build.md',
                     'commands/gradle-build.md',
                     'commands/kotlin-build.md',
                     'commands/react-build.md'):
            with self.subTest(thirty_third_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('agents/homelab-architect.md',
                     'skills/homelab-network-readiness/SKILL.md',
                     'skills/homelab-network-setup/SKILL.md',
                     'skills/homelab-pihole-dns/SKILL.md',
                     'skills/homelab-vlan-segmentation/SKILL.md',
                     'skills/homelab-wireguard-vpn/SKILL.md',
                     'agents/network-architect.md',
                     'agents/network-config-reviewer.md',
                     'agents/network-troubleshooter.md',
                     'skills/cisco-ios-patterns/SKILL.md',
                     'skills/netmiko-ssh-automation/SKILL.md',
                     'skills/network-bgp-diagnostics/SKILL.md',
                     'skills/network-config-validation/SKILL.md',
                     'skills/network-interface-health/SKILL.md'):
            with self.subTest(thirty_second_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('agents/cpp-reviewer.md',
                     'agents/csharp-reviewer.md',
                     'agents/fsharp-reviewer.md',
                     'agents/go-reviewer.md',
                     'agents/java-reviewer.md',
                     'agents/kotlin-reviewer.md',
                     'agents/php-reviewer.md',
                     'agents/python-reviewer.md',
                     'agents/ruby-reviewer.md',
                     'agents/swift-reviewer.md',
                     'agents/typescript-reviewer.md',
                     'commands/cpp-review.md',
                     'commands/cpp-test.md',
                     'commands/go-review.md',
                     'commands/go-test.md',
                     'commands/kotlin-review.md',
                     'commands/kotlin-test.md',
                     'commands/python-review.md'):
            with self.subTest(thirty_first_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('agents/security-reviewer.md',
                     'commands/security-scan.md',
                     'skills/security-scan/SKILL.md',
                     'skills/django-security/SKILL.md',
                     'skills/springboot-security/SKILL.md',
                     'skills/laravel-security/SKILL.md',
                     'skills/rails-security/SKILL.md',
                     'skills/quarkus-security/SKILL.md'):
            with self.subTest(thirtieth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/python-testing/SKILL.md',
                     'skills/cpp-testing/SKILL.md',
                     'skills/csharp-testing/SKILL.md',
                     'skills/fsharp-testing/SKILL.md',
                     'skills/golang-testing/SKILL.md',
                     'skills/kotlin-testing/SKILL.md',
                     'skills/react-testing/SKILL.md',
                     'skills/swift-protocol-di-testing/SKILL.md'):
            with self.subTest(twenty_ninth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/django-celery/SKILL.md',
                     'skills/django-patterns/SKILL.md',
                     'skills/fastapi-patterns/SKILL.md',
                     'skills/springboot-patterns/SKILL.md',
                     'skills/laravel-patterns/SKILL.md',
                     'skills/rails-patterns/SKILL.md',
                     'skills/quarkus-patterns/SKILL.md',
                     'skills/nestjs-patterns/SKILL.md'):
            with self.subTest(twenty_eighth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('agents/database-reviewer.md',
                     'skills/clickhouse-io/SKILL.md',
                     'skills/mysql-patterns/SKILL.md',
                     'skills/postgres-patterns/SKILL.md',
                     'skills/redis-patterns/SKILL.md',
                     'skills/jpa-patterns/SKILL.md',
                     'skills/kotlin-exposed-patterns/SKILL.md',
                     'skills/mybatis-patterns/SKILL.md',
                     'skills/prisma-patterns/SKILL.md'):
            with self.subTest(twenty_seventh_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/agentic-engineering/SKILL.md',
                     'skills/ai-first-engineering/SKILL.md',
                     'skills/santa-method/SKILL.md',
                     'commands/santa-loop.md'):
            with self.subTest(twenty_sixth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('commands/learn.md',
                     'commands/learn-eval.md',
                     'commands/evolve.md',
                     'commands/promote.md',
                     'commands/prune.md',
                     'commands/instinct-import.md',
                     'commands/instinct-export.md',
                     'commands/instinct-status.md'):
            with self.subTest(twenty_fifth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('commands/aside.md',
                     'commands/resume-session.md',
                     'commands/save-session.md',
                     'commands/sessions.md',
                     'commands/projects.md',
                     'commands/project-init.md',
                     'agents/conversation-analyzer.md',
                     'agents/chief-of-staff.md'):
            with self.subTest(twenty_fourth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/docker-patterns/SKILL.md',
                     'skills/kubernetes-patterns/SKILL.md',
                     'skills/terraform-patterns/SKILL.md',
                     'skills/uncloud/SKILL.md',
                     'skills/platform-factory/SKILL.md',
                     'skills/enterprise-agent-ops/SKILL.md'):
            with self.subTest(twenty_third_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/terminal-ops/SKILL.md',
                     'skills/terminal-opener/SKILL.md',
                     'skills/dmux-workflows/SKILL.md',
                     'skills/flox-environments/SKILL.md',
                     'commands/setup-pm.md',
                     'commands/pm2.md'):
            with self.subTest(twenty_second_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('agents/gan-planner.md',
                     'agents/gan-generator.md',
                     'agents/gan-evaluator.md',
                     'commands/gan-build.md',
                     'commands/gan-design.md',
                     'skills/gan-style-harness/SKILL.md'):
            with self.subTest(twenty_first_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('commands/model-route.md',
                     'commands/multi-backend.md',
                     'commands/multi-frontend.md',
                     'commands/multi-plan.md',
                     'commands/multi-execute.md',
                     'commands/multi-workflow.md',
                     'skills/team-builder/SKILL.md',
                     'skills/dev-team/SKILL.md',
                     'skills/devfleet/SKILL.md'):
            with self.subTest(twentieth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('commands/epic-decompose.md',
                     'commands/epic-claim.md',
                     'commands/epic-publish.md',
                     'commands/epic-sync.md',
                     'commands/epic-unblock.md',
                     'commands/epic-validate.md',
                     'commands/epic-review.md',
                     'skills/orch-add-feature/SKILL.md',
                     'skills/orch-change-feature/SKILL.md',
                     'skills/orch-fix-defect/SKILL.md',
                     'skills/orch-refine-code/SKILL.md',
                     'skills/orch-build-mvp/SKILL.md',
                     'commands/orch-add-feature.md',
                     'commands/orch-change-feature.md',
                     'commands/orch-fix-defect.md',
                     'commands/orch-refine-code.md',
                     'commands/orch-build-mvp.md',
                     'commands/orch-review.md',
                     'commands/plan.md',
                     'commands/prp-plan.md',
                     'commands/prp-implement.md',
                     'commands/feature-dev.md'):
            with self.subTest(nineteenth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/git-workflow/SKILL.md',
                     'skills/conventional-commit-review/SKILL.md',
                     'skills/github-ops/SKILL.md',
                     'skills/issue-review/SKILL.md',
                     'commands/pr.md',
                     'commands/review-pr.md',
                     'commands/issue-review.md',
                     'commands/prp-commit.md',
                     'commands/prp-pr.md'):
            with self.subTest(eighteenth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/kotlin-coroutines-flows/SKILL.md',
                     'skills/swift-actor-persistence/SKILL.md',
                     'skills/swift-concurrency-6-2/SKILL.md'):
            with self.subTest(seventeenth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/motion-foundations/SKILL.md',
                     'skills/motion-patterns/SKILL.md',
                     'skills/motion-advanced/SKILL.md',
                     'skills/liquid-glass-design/SKILL.md',
                     'skills/browser-qa/SKILL.md',
                     'skills/windows-desktop-e2e/SKILL.md',
                     'skills/ui-demo/SKILL.md',
                     'skills/ui-canvas/SKILL.md',
                     'skills/blender-motion-state-inspection/SKILL.md',
                     'skills/remotion-video-creation/SKILL.md',
                     'commands/ui-canvas.md'):
            with self.subTest(sixteenth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/i18n-sync/SKILL.md',
                     'skills/yoruba-localization-testing/SKILL.md',
                     'skills/bengali-nlp/SKILL.md',
                     'agents/bengali-reviewer.md',
                     'skills/accessibility/SKILL.md',
                     'skills/frontend-a11y/SKILL.md',
                     'agents/a11y-architect.md',
                     'skills/design-system/SKILL.md',
                     'skills/frontend-design-direction/SKILL.md',
                     'skills/inherit-legacy-style/SKILL.md',
                     'skills/make-interfaces-feel-better/SKILL.md',
                     'skills/click-path-audit/SKILL.md'):
            with self.subTest(fifteenth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/rust-patterns/SKILL.md',
                     'skills/rust-testing/SKILL.md',
                     'agents/rust-build-resolver.md',
                     'agents/rust-reviewer.md',
                     'commands/rust-build.md',
                     'commands/rust-review.md',
                     'commands/rust-test.md',
                     'skills/error-handling/SKILL.md',
                     'skills/api-design/SKILL.md',
                     'skills/hexagonal-architecture/SKILL.md',
                     'skills/backend-patterns/SKILL.md',
                     'skills/coding-standards/SKILL.md'):
            with self.subTest(fourteenth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/knowledge-ops/SKILL.md',
                     'skills/research-ops/SKILL.md',
                     'skills/deep-research/SKILL.md',
                     'skills/documentation-lookup/SKILL.md',
                     'agents/docs-lookup.md',
                     'skills/repo-scan/SKILL.md',
                     'skills/code-tour/SKILL.md',
                     'skills/prompt-optimizer/SKILL.md'):
            with self.subTest(thirteenth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/gateguard/SKILL.md',
                     'skills/safety-guard/SKILL.md',
                     'skills/hookify-rules/SKILL.md',
                     'commands/hookify.md',
                     'commands/hookify-configure.md',
                     'commands/hookify-help.md',
                     'commands/hookify-list.md',
                     'skills/canary-watch/SKILL.md',
                     'agents/loop-operator.md',
                     'commands/loop-start.md',
                     'commands/loop-status.md'):
            with self.subTest(twelfth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/skill-host-compat/SKILL.md',
                     'skills/skill-comply/SKILL.md',
                     'commands/skill-host-compat.md',
                     'commands/skill-create.md',
                     'commands/skill-health.md',
                     'skills/config-health/SKILL.md',
                     'skills/config-gc/SKILL.md',
                     'skills/agent-sort/SKILL.md',
                     'commands/harness-audit.md',
                     'agents/agent-evaluator.md',
                     'skills/council/SKILL.md',
                     'skills/council-multi-model/SKILL.md'):
            with self.subTest(eleventh_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('agents/architect.md',
                     'agents/code-architect.md',
                     'agents/code-reviewer.md',
                     'agents/code-simplifier.md',
                     'agents/comment-analyzer.md',
                     'agents/commit-reviewer.md',
                     'agents/build-error-resolver.md',
                     'agents/refactor-cleaner.md',
                     'agents/silent-failure-hunter.md',
                     'agents/type-design-analyzer.md',
                     'agents/doc-updater.md',
                     'agents/tdd-guide.md',
                     'commands/build-fix.md',
                     'commands/code-review.md',
                     'commands/refactor-clean.md',
                     'commands/checkpoint.md',
                     'commands/update-docs.md'):
            with self.subTest(tenth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/benchmark/SKILL.md',
                     'skills/benchmark-methodology/SKILL.md',
                     'skills/benchmark-optimization-loop/SKILL.md',
                     'skills/content-hash-cache-pattern/SKILL.md',
                     'skills/cost-aware-llm-pipeline/SKILL.md',
                     'skills/cost-tracking/SKILL.md',
                     'skills/prompt-caching-strategy/SKILL.md',
                     'skills/data-throughput-accelerator/SKILL.md',
                     'skills/latency-critical-systems/SKILL.md',
                     'skills/regex-vs-llm-structured-text/SKILL.md',
                     'skills/token-budget-advisor/SKILL.md',
                     'agents/performance-optimizer.md',
                     'agents/harness-optimizer.md'):
            with self.subTest(ninth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/product-capability/SKILL.md',
                     'skills/product-lens/SKILL.md',
                     'skills/intent-driven-development/SKILL.md',
                     'skills/docs-governance/SKILL.md',
                     'skills/living-docs-governance/SKILL.md',
                     'skills/architecture-decision-records/SKILL.md',
                     'skills/story-lifecycle/SKILL.md',
                     'skills/project-flow-ops/SKILL.md',
                     'skills/orch-pipeline/SKILL.md',
                     'skills/delivery-gate/SKILL.md',
                     'skills/brownfield-retrospective/SKILL.md',
                     'skills/rules-distill/SKILL.md'):
            with self.subTest(eighth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/agent-runtime-gateway-smoke-test/SKILL.md',
                     'skills/ai-regression-testing/SKILL.md',
                     'skills/production-audit/SKILL.md',
                     'skills/test-collaboration/SKILL.md',
                     'skills/e2e-testing/SKILL.md',
                     'agents/pr-test-analyzer.md',
                     'skills/tdd-workflow/SKILL.md',
                     'commands/test-coverage.md',
                     'skills/deployment-patterns/SKILL.md',
                     'skills/automation-audit-ops/SKILL.md',
                     'commands/quality-gate.md'):
            with self.subTest(seventh_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/agent-security-hardening/SKILL.md',
                     'skills/mcp-dependency-review/SKILL.md',
                     'skills/contract-first/SKILL.md',
                     'skills/database-migrations/SKILL.md',
                     'skills/workspace-surface-audit/SKILL.md',
                     'skills/security-review/SKILL.md'):
            with self.subTest(sixth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/continuous-learning-v2/SKILL.md',
                     'skills/continuous-learning/SKILL.md',
                     'skills/strategic-compact/SKILL.md',
                     'skills/search-first/SKILL.md',
                     'skills/unified-memory/SKILL.md',
                     'skills/skill-scout/SKILL.md'):
            with self.subTest(fifth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/autonomous-loops/SKILL.md',
                     'skills/continuous-agent-loop/SKILL.md',
                     'skills/agent-harness-construction/SKILL.md',
                     'skills/autonomous-agent-harness/SKILL.md',
                     'skills/eval-harness/SKILL.md',
                     'skills/agent-self-evaluation/SKILL.md',
                     'skills/iterative-retrieval/SKILL.md'):
            with self.subTest(fourth_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('skills/parallel-execution-optimizer/SKILL.md',
                     'skills/dynamic-workflow-mode/SKILL.md',
                     'skills/module-governance/SKILL.md',
                     'skills/recursive-decision-ledger/SKILL.md',
                     'skills/agent-introspection-debugging/SKILL.md',
                     'skills/loop-design-check/SKILL.md',
                     'skills/operator-approval-loop/SKILL.md',
                     'skills/team-agent-orchestration/SKILL.md',
                     'skills/agent-eval/SKILL.md',
                     'skills/verification-loop/SKILL.md'):
            with self.subTest(third_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        for path in ('agents/planner.md',
                     'skills/change-impact/SKILL.md',
                     'skills/agent-architecture-audit/SKILL.md',
                     'skills/plan-orchestrate/SKILL.md',
                     'skills/agentic-os/SKILL.md',
                     'agents/spec-miner.md',
                     'skills/module-regression/SKILL.md',
                     'skills/context-and-decisions/SKILL.md',
                     'skills/context-budget/SKILL.md'):
            with self.subTest(second_slice=path):
                result = lookup(index, 'ecc', path)
                self.assertEqual(result['decision'], 'SKIP')
                self.assertEqual(result['receipt'], 'experiments/061-ecc-macro-entry-distillation.md')
        self.check('ecc', 'DELTA', '--slice', covered[1], '--reopen')
        self.check('https://github.com/affaan-m/ECC/blob/4adeee6732a12d1540f49a4d50a38ce8c97f9a53/' + covered[1], 'SKIP')
        self.check('https://github.com/affaan-m/ECC/blob/' + 'a' * 40 + '/' + covered[1], 'UNKNOWN')
        self.check('ecc', 'UNKNOWN', '--reopen')

    def test_distilled_name_cache(self):
        index = load(ROOT / 'experiments' / 'source-intake.json')
        for name in ('Remotion', '리모션', 'remotion-video-creation'):
            with self.subTest(name=name):
                row = self.check(name, 'SKIP')
                self.assertEqual(row['slice'], 'skills/remotion-video-creation/SKILL.md')
                self.assertIn('42 scoped checks', row['distilled'][0]['scope'])
        direct = lookup(index, 'ecc', 'skills/remotion-video-creation/SKILL.md')
        self.assertEqual(direct['distilled'][0]['names'], ['Remotion', '리모션', 'remotion-video-creation'])
        self.assertEqual(self.check('Remotion', 'DELTA', '--reopen')['decision'], 'DELTA')
        stale = lookup(index, 'https://github.com/affaan-m/ecc/blob/' + 'a'*40 + '/skills/remotion-video-creation/SKILL.md')
        self.assertEqual(stale['decision'], 'UNKNOWN')
        self.assertIn('distilled', stale)
        self.assertNotIn('distilled', lookup(index, 'ecc', 'skills/blueprint/SKILL.md'))
        self.assertIn('distilled', lookup(index, 'addy'))
        self.assertIn('distilled', lookup(index, 'rustify'))
        p = subprocess.run([sys.executable, str(TOOL), '--list-distilled'], capture_output=True, text=True, check=True)
        self.assertTrue(any('리모션' in row['names'] for row in json.loads(p.stdout)))
        index['sources'][0]['distilled'] = [{
            'slice': '', 'names': ['리모션'], 'revision': index['sources'][0]['revision'],
            'scope': 'synthetic', 'receipt': 'synthetic.md',
            'recorded_at': '2026-11-28T00:00:00Z', 'evidence_revision': 'a'*40}]
        with self.assertRaises(ValueError):
            lookup(index, '리모션')

    def test_distillation_dates_and_version_delta(self):
        index = load(ROOT / 'experiments' / 'source-intake.json')
        for name in ('Addy', 'Pstack', 'Tzaim', 'Rustify', 'ECC', 'Remotion'):
            with self.subTest(name=name):
                row = lookup(index, name)
                self.assertIn('distilled', row)
                record = row['distilled'][-1]
                self.assertRegex(record['recorded_at'], r'^2026-11-2[78]T')
                self.assertEqual(row['comparison']['state'], 'NOT_CHECKED')
                self.assertEqual(row['comparison']['baseline_revision'], record['revision'])
                same = lookup(index, name, target_revision=record['revision'])
                self.assertEqual(same['comparison']['state'], 'SAME')
                changed = lookup(index, name, target_revision='a'*40)
                self.assertEqual(changed['comparison']['state'], 'DIFFERENT')
                self.assertEqual(changed['decision'], 'UNKNOWN')
                self.assertEqual(changed['comparison']['baseline_revision'], record['revision'])
        self.assertEqual(lookup(index, 'ECC')['decision'], 'UNKNOWN')
        p = self.check('리모션', 'UNKNOWN', '--revision', 'a'*40)
        self.assertEqual(p['comparison']['state'], 'DIFFERENT')
        self.check('리모션', 'UNKNOWN', '--revision', 'main')
        row = next(x for x in index['sources'] if x['id']=='github.com/affaan-m/ecc')
        entry = next(x for x in row['distilled'] if x['slice']=='skills/remotion-video-creation/SKILL.md')
        row['distilled'].append({**entry, 'revision': 'b'*40,
                                 'recorded_at': '2026-11-29T00:00:00Z'})
        history = lookup(index, '리모션', target_revision='b'*40)
        self.assertEqual(len(history['distilled']), 2)
        self.assertEqual(history['comparison']['state'], 'SAME')
        self.assertEqual(history['decision'], 'UNKNOWN')
        entry['recorded_at'] = '2026-02-30T00:00:00Z'
        with self.assertRaises(ValueError):
            lookup(index, '리모션')

    def test_provider_proofs_are_not_distillation(self):
        index = load(ROOT / 'experiments' / 'source-intake.json')
        row = lookup(index, 'REA native ELF reconstruction')
        self.assertEqual(row['provider_proofs'][0]['classification'], 'provider-proof')
        self.assertFalse(any(x['scope'] == row['provider_proofs'][0]['scope'] and x['revision'] == row['provider_proofs'][0]['revision'] for x in row.get('distilled', [])))
        p = subprocess.run([sys.executable, str(TOOL), '--list-distilled'], capture_output=True, text=True, check=True)
        rea = next(x for x in index['sources'] if x['id'] == 'github.com/morluto/rea')
        self.assertGreaterEqual(len(rea['provider_proofs']), 15)
        listed = json.loads(p.stdout)
        for proof in rea['provider_proofs']:
            self.assertFalse(any(x['source'] == rea['id'] and x['slice'] == proof['slice'] and x['revision'] == proof['revision'] and x['scope'] == proof['scope'] for x in listed))

    def test_reopen(self):
        self.check('tzaim', 'DELTA', '--reopen', '--slice', 'src/scroll.rs')
        self.check('tzaim', 'UNKNOWN', '--reopen')
        self.check('https://github.com/example-org/ui-kit/tree/' + 'a' * 40, 'UNKNOWN')
        self.check('https://github.com/example-org/ui-kit/tree/4e0b315217bd4e48f20336e0d61ad35ce77e973d', 'SKIP')
        self.check('https://github.com/cursor/plugins/tree/feature/branch/pstack', 'UNKNOWN')
        self.check('https://github.com/github/spec-kit/blob/' + 'a' * 40 + '/templates/commands/analyze.md', 'UNKNOWN')

    def test_matt_source_alias_casefold(self):
        for alias in ('Matt Pocock', 'matt pocock', 'MATT POCOCK', '멧포콕'):
            with self.subTest(alias=alias):
                row = self.check(alias, 'SKIP')
                self.assertEqual(row['receipt'], 'experiments/matt-pocock-intake.md')
        index = load(ROOT / 'experiments' / 'source-intake.json')
        aliases = [a.casefold() for row in index['sources'] for a in row['aliases']]
        self.assertEqual(len(aliases), len(set(aliases)))

    def test_bad_index(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'index.json'
            for value in ('{"sources": [], "sources": []}', '{"sources": [null]}', '{"sources": null}'):
                path.write_text(value)
                self.check('addy', 'UNKNOWN', '--index', str(path))
            self.check('addy', 'UNKNOWN', '--index', str(path.with_name('missing.json')))

    def test_unresolved(self):
        for s in ('new-skill', 'poteto-mode', 'https://evil.example/github.com/addyosmani/agent-skills',
                  'https://github.com/cursor/plugins/tree/main/pstack/../other'):
            self.check(s, 'UNKNOWN')


    def test_generative_media_entrypoint_disposition(self):
        from batch_plan import plan
        fixture = load(ROOT / 'experiments/fixtures/generative-media-entrypoints.json')
        index = load(ROOT / 'experiments/source-intake.json')
        groups = fixture['groups']
        paths = [p for group in groups for p in group['paths']]
        self.assertEqual(len(paths), 153)
        self.assertEqual(len(set(paths)), 153)
        self.assertEqual(len(groups), 25)
        self.check('generative-media-skills', 'UNKNOWN')
        self.check('generative-media-skills', 'SKIP', '--slice', 'SKILL_INDEX.md')
        for path in paths:
            self.assertEqual(lookup(index, fixture['source'], path,
                                    target_revision=fixture['revision'])['decision'], 'DELTA')
        prefix = 'https://github.com/calesthio/generative-media-skills/blob/' + fixture['revision'] + '/'
        observed = set()
        for filename in ('foley', 'dialogue-localization', 'score-direction',
                         'rig-2d', 'compositing', 'asset-capture',
                         'provider-visual', 'provider-speech', 'provider-audio',
                         'provider-spatial-analysis', 'format-constraints',
                         'runtime-contracts', 'delivery-evidence', 'production-direction'):
            data = load(ROOT / 'packages/media/quarks' / (filename + '.json'))
            refs = data.get('sources', []) + [r['source'] for r in data.get('records', {}).values()]
            observed.update(r[len(prefix):] for r in refs if r.startswith(prefix))
        self.assertEqual(observed, set(paths))
        units = [dict(id=g['family']+'/'+g['category'], estimate_ms=None,
                      depends_on=[], acceptance='entrypoint reference reconciliation',
                      reads=g['paths'], writes=[], footprint_complete=True) for g in groups]
        result = plan(dict(schema='adf/batch-plan@1', budget_ms=None, units=units))
        self.assertEqual(result['decision'], 'SINGLE')
        self.assertEqual(result['batches'][0], [u['id'] for u in units])
        print('ADF_GENERATIVE_MEDIA_REFERENCE_COVERAGE', len(observed), 'of', len(paths),
              'all leaf source lookups remain DELTA')


if __name__ == '__main__':
    unittest.main()
