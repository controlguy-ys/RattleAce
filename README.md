# RATTLER

[Rattle](https://github.com/anthropics/rattle)로 만든 레이트레이싱 전투기 액션 게임. 비행역학, 전투, 모델, 지형, 모든 광선이 Rattle이고, 페이지(JS)는 화면·입력·소리·GPU 연결만 맡는다.

**[바로 하기](https://controlguy-ys.github.io/RattleAce/)** (WebGPU를 지원하는 브라우저 필요)

| | |
|---|---|
| ![해 질 녘의 도시](docs/city.jpg) | ![빌딩 사이](docs/canyon.jpg) |
| ![밤의 강](docs/neon.jpg) | ![조종석](docs/cockpit.jpg) |
| ![미사일 시점](docs/missile.jpg) | ![격추](docs/kill.jpg) |

## 실행

빌드한 파일이 `web/v6`에 들어 있어 Node.js만 있으면 된다.

```
node tools/serve.mjs
```

http://localhost:8795 를 연다.

## 임무

| 임무 | 내용 |
|---|---|
| 새벽 초계 / 분지의 불 / 맨티스 | 공중전 / 함대와 기지 공격 / 적 에이스 편대 |
| 유리 협곡 | 초고층 도심에서 헬기와 방공차량을 잡고, 강을 따라 오는 순항 미사일로부터 중앙 타워를 지킨다 |
| 네온 비행 / 자유 비행 | 밤의 도시 / 활주로 이륙 |

도시는 약 8 × 7km이고 탑은 1km에 이른다. 건물, 다리, 구름다리는 모두 부딪히며 미사일과 총알도 막는다. 건물에 가린 표적은 잠기지 않고, 건물 뒤로 숨으면 적도 쏘지 못한다. 비행 보조를 켜면 부딪히기 직전에 빠져나갈 길을 찾아 스스로 피한다.

## 조작

| 키 | 동작 |
|---|---|
| W S / ↑ ↓ | 기수 내림 · 올림 |
| A D / ← → | 좌우 롤 |
| Q E | 러더 |
| Shift / Z | 가속 · 애프터버너 / 감속 · 에어브레이크 |
| Enter · 우클릭 | 미사일 (누르고 있으면 미사일 시점) |
| Space · 좌클릭 | 기총 |
| Tab / R / F | 표적 전환 / 무장 전환 / 플레어 |
| V · 1 ~ 0 / C | 시점 전환 · 고르기 / 표적 주시 |

시점은 추적, 멀리, 조종석, 기수, 꼬리, 날개, 정면, 표적 주시, 지나가기, 자유의 열 가지다. 게임패드도 되고, 나머지 키는 게임의 "조작"에 있다.

### 휴대폰

![휴대폰 화면](docs/phone.jpg)

| 손가락 | 동작 |
|---|---|
| 왼쪽 화면 아무 데나 | 스틱. 기울인 만큼 기체가 기울고 놓으면 수평 (설정에서 끌 수 있다) |
| 추력 레버 | 놓은 자리에 머문다. 끝까지 내리고 있으면 브레이크 |
| 러더 막대, 또는 기총을 누른 채 옆으로 | 러더 |
| 적기 두드리기 | 표적으로 잡기 |
| 빈 곳 끌기 / 두 손가락 | 둘러보기 / 시점 거리 |
| 눈 그림 | 버튼 숨기기. 숨겨도 같은 자리에서 눌린다 |

## 구조

```
src/*.rs ─ Rattle 컴파일러(WSL) ─ IR ─┬─ backend/ir2wasm.mjs ─ WebAssembly (비행, 전투, 모델)
                                      └─ backend/ir2wgsl.mjs ─ WGSL (광선 커널, WebGPU)
```

| 파일 | 내용 |
|---|---|
| `fly.rs` | 6자유도 비행. 날개 17개 조각의 국소 기류, 실속, 충격파 항력, 플라이바이와이어, 말굽와류 |
| `war.rs` | 적기 AI, 비례항법 미사일, 기총, 플레어, 폭발, 파편, 연기 |
| `game.rs`, `scene.rs` | 무장과 임무 진행 / 카메라, 부품 배치, 입자, HUD용 보고 |
| `jet.rs`, `pit.rs`, `props.rs`, `mesh.rs` | 기체, 조종석, 소품, 도형과 상자 나무 |
| `kern.rs`, `film.rs` | 1차 광선 → 그림자 → 간접광 → 반사 → 누적·잡음 제거 → 구름 → 합성 → 업스케일 → 블룸 → 현상 |
| `air.rs`, `cloud.rs`, `sea.rs`, `land.rs`, `shade.rs` | 대기 산란, 볼류메트릭 구름, FFT 파도, 지형 광선, 재질 |
| `town.rs` | 도시: 거리, 탑, 간판, 다리와 충돌용 상자, 건물 사이에서 빠져나갈 길 찾기 |
| `make_land.rs`, `places.rs` | 빌드할 때 한 번 지형을 만든다(물방울 침식 310만 개) / 장소 |

거울은 `jet.rs`의 `bow()` 곡선을 따라 붙는다. 구름 잡음은 GPU가 한 번 굽고 `card.js`가 버퍼 끝에서부터 위치를 계산해 복사하므로 `cloud::Bake`의 크기와 패딩이 16바이트 배수여야 한다.

## 빌드

Windows, Git Bash, WSL이 필요하다. **IR을 출력하도록 고친 Rattle 컴파일러가 있어야 하며, 이 저장소에는 들어 있지 않다.** 컴파일러 위치는 `tools/env.sh`에 적는다.

```
bash run.sh land.sh && node tools/land.mjs   # 지형 (한 번)
bash build.sh                                # 나머지
```

`--unproved` 빌드이므로 Rattle의 안전성 증명은 적용되지 않는다.

웹에 올릴 때는 커밋한 뒤 `bash tools/pages.sh`를 돌린다. 파일을 바꿨으면 `web/v6` 폴더 번호를 올린다(브라우저가 옛 파일을 기억한다).

## 시험

앞의 다섯 가지는 빌드 환경과 결과(`out/`)가 있어야 하고, 나머지는 `serve.mjs`를 켠 상태에서 Chrome으로 돌린다.

| 시험 | 하는 일 |
|---|---|
| `bash run.sh fly.sh` | 화면 없이 기동하며 수치 확인 |
| `node tools/bot.mjs 임무 난이도 [초] [-v]` | 자동 조종사가 임무를 끝까지 플레이 |
| `bash tools/odds.sh [횟수]` | 임무·난이도별 자동 조종사 승률 (12회 기준 약 30초) |
| `node tools/streets.mjs [횟수]` | 도심 저공을 난폭하게 날며 비행 보조가 충돌을 막는지 확인 |
| `node tools/ground.mjs` | 활주로에서 속도별 러더 조향과 기울기 확인 |
| `bash tools/check.sh [win half mouse pad rudder touch thumbs city]` | 실제 페이지에서 승리, 중간 지점 재개, 잠금 없는 마우스, 게임패드(가짜 장치), 러더, 터치 조작(`touch`, `thumbs`), 도심 임무(`city`) 확인 |
| `node tools/view.mjs 포트 JSON`, `node tools/fight.mjs 포트 W H 출력` | 장면 촬영, 미사일 격추 촬영 |
| `node tools/cost.mjs 포트 W H 배율 임무:시점` | 패스별 GPU 시간(다른 것과 함께 돌리지 말 것) |
| `node tools/ear.mjs 포트` | 소리 크기와 깨짐 |
| `node tools/clouds/slice.mjs new X Z 간격` | 구름 모양을 단면 그림으로 확인 (`out/v3/slice_new.png`) |

## 다른 저작물

`web/v6/ace.wasm`에는 Rattle 표준 라이브러리의 일부가 컴파일되어 들어 있다. 그 라이선스(Apache-2.0)와 고지는 `third_party/rattle`에 있다.
