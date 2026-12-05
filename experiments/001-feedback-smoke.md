# P6 — 실험 001: 자연어 루프 스모크 테스트

상태: 실제 도구 실행을 포함한 수동 단일 에이전트 실험. 독립 Eval, 자동 실행기, 실제 UI 검증, 비교군 성능 측정은 아니다.

## 임무와 환경

격리된 임시 디렉터리, Python 3.13.5 표준 라이브러리. Python은 시험 대상의 언어일 뿐 ADF의 구현 스택이 아니다. 임무는 label_size의 기본 반환값 16을 12로 바꾸되 범위 제한과 독립 slug 기능, 기존 테스트를 유지하는 것이다. UI 렌더링은 시험 대상이 아니다. 실패 복귀를 시험하기 위해 최초 변경을 의도적으로 불완전하게 주입했다.

## 실제 실행 기록

| 단계 | 관찰 및 판정 |
| --- | --- |
| 水 현재 상태 | 기본 반환값 16; 기준 테스트 3개 통과 |
| 木 경로 | 대상 확인 → 변형 → 관련 검증; 실패 시 국소 복구 |
| 火 변형 (의도적 결함 주입) | DEFAULT_SIZE만 16에서 12로 변경 |
| 土 검증 | test_label 2개 중 1개 실패, AssertionError: 16 != 12, 종료 코드 1 |
| Feedback | 검증 실패로 분류. 원래 임무와 테스트를 유지하고 기본 인수 불일치만 복구 |
| 金 분석 | 함수 기본 인수에 16이 하드코딩되어 있음을 소스에서 확인 |
| 火 복구 | 기본 인수를 DEFAULT_SIZE에 연결 |
| 土 재검증 | test_label 2개 통과, 별도 실제 호출의 반환값 12 확인 |
| 증거 재사용 | slug.py 및 test_slug.py의 SHA-256이 기준값과 일치; 의존 코드에 label import 없음; 동일 Python 버전. 독립 slug 테스트 기준 증거 재사용 |
| 상위 임무 | 기본값 12, 기존 범위 제한 및 slug 유지 조건 충족 |
| 별도 음성 대조 | 존재하지 않는 검증 실행 파일 호출, 종료 코드 127. 다른 증거가 없는 조건은 UNKNOWN으로 처리 |
| 별도 전체 대조 검사 | 최종 test_label + test_slug 3개 모두 통과. 증분 경로의 일부가 아닌 대조 확인 |

증거 재사용 경로에서는 독립 slug 테스트를 다시 실행하지 않았다. 이후 별도 전체 대조 검사에서는 실행하였다. 전체 테스트가 매우 작으므로 시간 절감 효과를 주장하지 않는다.

## 재현용 시험 자료

새 임시 디렉터리에서 아래 파일을 만든다. 기존 프로젝트 파일을 덮어쓰지 않는다.

```python
# label.py
DEFAULT_SIZE = 16

def label_size(size=16):
    return max(10, min(24, size))
```

```python
# slug.py
def slug(text):
    return '-'.join(text.lower().split())
```

```python
# test_label.py
import unittest
from label import DEFAULT_SIZE, label_size

class LabelTests(unittest.TestCase):
    def test_default_matches_config(self):
        self.assertEqual(label_size(), DEFAULT_SIZE)
    def test_bounds(self):
        self.assertEqual((label_size(1), label_size(99), label_size(14)), (10, 24, 14))
```

```python
# test_slug.py
import unittest
from slug import slug

class SlugTests(unittest.TestCase):
    def test_slug(self):
        self.assertEqual(slug(' Hello World '), 'hello-world')
```

실행 명령 (Linux, Python 3):
```sh
export PYTHONDONTWRITEBYTECODE=1
python -m unittest -v test_label test_slug
sha256sum slug.py test_slug.py test_label.py > baseline.sha
python -c 'from label import label_size; print(label_size())'
# 의도적 불완전 변경
sed -i 's/DEFAULT_SIZE = 16/DEFAULT_SIZE = 12/' label.py
python -m unittest -v test_label  # 예상 실패 1건, 종료 코드 1
cat label.py
# 국소 복구
sed -i 's/def label_size(size=16):/def label_size(size=DEFAULT_SIZE):/' label.py
python -m unittest -v test_label
python -c 'from label import label_size; assert label_size()==12; print(label_size())'
sha256sum -c baseline.sha
# 별도 음성 대조: 존재하지 않는 파일에 한함
./not-installed-verifier  # 예상 종료 코드 127
# 별도 전체 대조
python -m unittest -v test_label test_slug
```

## 발견과 한계

- 재할당과 복귀는 기존 노드 조합으로 표현할 수 있었다. 별도의 복구 스킬이 필요하지 않았다.
- 실패가 발생해도 테스트 자체를 수정하거나 완료 기준을 완화할 필요가 없었다.
- 검증 재사용에는 변경 파일 목록만으로는 부족하며 실제 의존 관계와 환경의 유효성이 필요하다. 이 시험은 의존 관계가 단순한 격리 사례다.
- 기준 증거와 복구 후 증거를 비교할 때 목표의 실제 값에 대한 직접 확인이 필요하다. 설정과 함수가 서로 일치하는지만 검사하면 둘 다 잘못된 경우를 놓칠 수 있다.
- 본 실험은 설계자가 의도적으로 결함을 넣고 직접 복구했다. 자연어 규약을 낯선 에이전트가 독립적으로 준수하는지, 실제 대규모 프로젝트에서 증분 검증이 안전한지는 미검증이다.
- 순방향/역방향/프리셋 우선의 실제 비교는 아직 수행하지 않았다. 다음 실험에서는 동일 초기 상태와 임무로 독립 실행하여 비교한다.

다음 P6 후보: 새로운 에이전트 세션으로 규약만 제공하고 작은 수정·실제 버그·읽기 전용 조사·검증 불가·복귀 사례를 실행한다. 비교군 측정은 정확성 및 필수 조건 충족을 우선한다.
