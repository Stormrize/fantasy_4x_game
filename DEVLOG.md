# DEVLOG

Короткий дневник изменений. Новые записи добавляются сверху.
Формат: дата, задача, что изменено, затронутые файлы, тесты, примечания.

## 2026-12-27 - Обслуживание строителей едой

**Задача:** добавить списание еды за строителей (5 еды/ход), чтобы еда
учитывала всех юнитов.

**Сделано:**

- Добавлена константа `HELPER_FOOD_UPKEEP: Food = 5` в
  `src/world/game_resources/data/unit.rs`.
- `unit_food_upkeep` в `update_world.rs` теперь суммирует обслуживание
  боевых юнитов и строителей (5 еды за каждого строителя).
- В карточке строителя добавлена строка обслуживания `5f`.
- Тест `helper_upkeep_is_paid_from_food`; техплан обновлён.

**Файлы:** `src/world/game_resources/data/unit.rs`,
`src/game/game_logic_plugin/action/action_systems/update_world.rs`,
`src/game/game_logic_plugin/action/action_systems/tests/update_world_tests.rs`,
`src/ui/in_game_ui/sidebar/detail/unit.rs`, `design/implementation_plan.md`.

**Тесты:** `cargo test --quiet` — 247 passed, 0 failed.

## 2026-12-27 - Реализация раннего баланса по техплану

**Задача:** реализовать `design/implementation_plan.md` по пунктам с отдельными
коммитами.

**Сделано (коммиты по порядку):**

- `1633ac9` — старт без науки (science 0) и еда как обслуживание боевых юнитов
  (`LevelCost.maintenance` списывается из еды в `update_world`, подпись `f` в
  карточке юнита), тесты на списание и обрезку до нуля.
- `66238ba` — наука только с `ResearchCenter` (у городов 0), доходы 3/6/10,
  содержание 3/5/8, цены дерева 20/40/80, корни 10–15 золота, у `Road`
  содержание 0; тесты тиров и единственного источника науки.
- `6f81baa` — замедление экономики (целевые доходы/цены/содержание столицы,
  `House`, `MediumBuilding`, `LargeBuilding`, `ResearchCenter`), исправление
  бага `MediumBuilding` L3 314 → 16, апгрейд зданий теперь стоит цену
  следующего уровня (`Levels::next_upgrade_cost`) в actions/AI/UI.
- `1e85c88` — детерминированный стартовый парк у столицы: 4 small / 1 medium /
  1 large и Gold 6, Science 2, Food 6 в радиусе 2, исключение занятых клеток
  из случайного прохода, валидация парка в генерации.
- `f250404` — боссы не ближе 6 гексов к любой реальной столице, фильтр
  кандидатов и валидация с перегенерацией сида; обновлены тесты боссов и
  добавлен регрессионный тест генерации Medium-карты.
- `758d4e3` — столица нанимает все архетипы (уровень юнита по уровню
  столицы, `spawn_capacity` 1/2/3), `RallyPoint` — дополнительный спавнер
  (2/4/6), ИИ выбирает любой спавнер (столицу или точку сбора).
- Синхронизированы описания `Capital`/`RallyPoint` в локализациях и
  `design/building_tree.md`.

**Файлы:** `src/world/game_configs.rs`, `src/world/game_resources/data/building.rs`,
`src/game/game_logic_plugin/action/action_systems/{update_world.rs,upgrade_entity.rs}`,
`src/game/game_logic_plugin/action/rules/spawn_rules.rs`,
`src/game/game_logic_plugin/ai/planning.rs`,
`src/generation/{mod.rs,boss_generation/generate_bosses.rs,resource_generator/*}`,
UI (`sidebar/detail/unit.rs`, `overhead/info.rs`), тесты, локализации,
`design/{building_tree.md,balance_audit.md,implementation_plan.md}`.

**Тесты:** `cargo test --quiet` — 246 passed, 0 failed.

**Примечания:** WIP-пункты раздела 7 техплана не реализовывались. Untracked
WIP пользователя (`tech_tree/`, `unlock.rs`, `right_panel/branches.rs` и др.)
не коммитился; в `tech_tree/popup.rs` при коммите заменить формат
обслуживания юнита `g` на `f`. Старые некоммиченные изменения в `planning.rs`
и `overhead/info.rs` сохранены в рабочем дереве (в коммиты попали только
наши хунки).

## 2026-12-27 - Техплан раннего баланса и детерминированного старта

**Задача:** оформить конкретный список изменений для реализации раннего
баланса (первые 5–10 ходов) с учётом решений пользователя.

**Сделано:**

- Создан `design/implementation_plan.md`: стартовый пакет (наука 0), еда как
  обслуживание боевых юнитов, замедление экономики (целевые доходы/цены/
  содержание), наука только с `ResearchCenter` и перенос открытия корней за
  пределы первых 10 ходов, детерминированный стартовый парк у столицы,
  боссы не ближе 6 гексов к столице (иначе перегенерация), найм боевых
  юнитов в столице с уровнем по уровню столицы и новая роль `RallyPoint`.
- Отдельным разделом зафиксированы WIP-пункты (нереализованные эффекты,
  статусы, редкие ресурсы, баги варваров/апгрейдов и т. д.) и критерии
  приёмки с тестами.

**Файлы:** `design/implementation_plan.md`, `DEVLOG.md`.

**Тесты:** код не менялся; `cargo test --quiet` — 228 passed, 0 failed.

**Примечания:** документ — план, игровые числа в коде не менялись.

## 2026-12-27 - Аудит данных и баланса ранней игры

**Задача:** собрать данные всех юнитов, зданий, ресурсов и боссов (включая
варваров) в один документ и сделать первичный анализ баланса первых
4–10 ходов, в том числе по скриншотам карт без тумана.

**Сделано:**

- Создан `design/balance_audit.md`: сводные таблицы юнитов всех 4 рас
  (Fire/Water/Stone/Barbarian) с ценами, обслуживанием, статами и
  способностями; таблицы всех 26 зданий по уровням; обычные и редкие
  ресурсы; боссы и правила их расстановки.
- Зафиксированы факты механики старта: 10g/20f/10s/20-40 маны, 1 строитель
  (3 заряда), доход столицы 10/10/2, списание стоимости апгрейдов по
  текущему уровню.
- Разобран баланс: ROI зданий, темп науки, манa-лимит, юниты/защита,
  нереализованные эффекты, а также баги (MediumBuilding L3 314g, дубли id
  варваров, мёртвая еда и обслуживание юнитов, тупиковые уровни юнитов).
- Предложена схема детерминированного стартового парка у столицы
  (фикс. биомы/ресурсы в радиусе 1–2, исключение из случайного прохода,
  валидация генерации) и ориентиры по ценам/ROI на первые 10 ходов.
- Проанализированы 5 скриншотов карт: перекос состава биомов между расами,
  8 серых анклавов варваров, отсутствие гарантированных ресурсов у столиц,
  боссы в стартовой зоне.

**Файлы:** `design/balance_audit.md`, `DEVLOG.md`.

**Тесты:** код не менялся; `cargo test --quiet` — 228 passed, 0 failed.

**Примечания:** документ — анализ и рекомендации, игровые числа в коде не
менялись. Отдельно стоит решить, чинить ли найденные баги (особенно 314
золота у MediumBuilding L3 и дубли id варваров) до настройки баланса.

## 2026-12-27 - 3D-модели и иконки общих ресурсов

**Задача:** сделать 3D-модели общих ресурсов (золото, мана, еда), убрать
цветовые `small_resource`/`medium_resource`/`large_resource` из расовых
`visual.ron`, добавить `ResourceAssets`, подключить модели в рендерер и
иконки в UI кодекса.

**Сделано:**

- Созданы Sculta-модели в `assets/models/resources/`: `gold.glb` (тупые
  золотые призмы на серой породе), `mana.glb` (острые кристаллы маны в
  разные стороны; маппится на `CommonKind::Science`), `food.glb`
  (дерево-куст с крупными листьями, красными и золотыми плодами).
- Превью 512×512 с прозрачным фоном лежат в
  `assets/models/resources/previews/<name>.png` и используются как иконки.
- `CommonKind` получил `Hash`, `model_path()`, `icon_path()` и
  `model_scale()`; модель/иконка общие для всех рас.
- Новый загрузчик `resource_assets_loader_plugin.rs` с `ResourceAssets`:
  грузится в `GameAssetsLoader`, ждётся в `all_game_assets_loaded` и
  складывается в `RenderConfig::resource_assets`.
- `resource_renderer.rs` спавнит `WorldAssetRoot`-модели вместо кубов;
  `FogMemory` хранит `CommonKind` вместо `LayerVisual` с расой/индексом.
- `RaceAssets` больше не хранит материалы ресурсов; поля ресурсов удалены
  из `RawRaceAssets` и всех четырёх `visual.ron`.
- Иконки ресурсов загружаются в `Icons::resources`
  (`icons_loader_plugin.rs`), используются в дереве кодекса и в заголовке
  detail-страницы `sidebar/detail/resources.rs`.

**Файлы:**
`assets/models/resources/{gold.glb,mana.glb,food.glb,previews/*.png,README.md}`,
`assets/core/races/*/visual.ron`,
`src/world/game_resources/data/{resource.rs,icons.rs,visual_race_data.rs}`,
`src/io/in_game_loading/{mod.rs,resource_assets_loader_plugin.rs,game_assets_loader_plugin.rs}`,
`src/io/startup_loading/icons_loader_plugin.rs`,
`src/world/game_configs.rs`,
`src/app/in_game_flow.rs`,
`src/game/renderer/{resource_renderer.rs,fog_memory.rs,mod.rs,chunk_renderer.rs}`,
`src/ui/in_game_ui/sidebar/{tree.rs,detail/resources.rs}`.

**Тесты:** `cargo test --quiet` — 228 passed, 0 failed.

**Примечания:** чек-лист `model_scale()` подобран по габаритам моделей,
чтобы ресурсы были заметно меньше зданий на тайле.

## 2026-12-27 - Перегенерация карты при неудачном сиде

**Задача:** убрать `unwrap()` при расстановке столиц и отклонять несбалансированные карты с перегенерацией на новом сиде.

**Сделано:**

- `PlayerInfluenceMap::flood_fill_balance` теперь возвращает
  `Option<PlayerInfluenceMap>`: если любой не-Barbarian игрок получает на 25%
  меньше клеток, чем игрок с максимальной территорией, возвращается `None`.
- `generate_map_resources` разбит на `try_generate_map_resources` и цикл
  попыток (до 64) с производным новым сидом (`next_seed`); итоговый сид
  возвращается и синхронизируется обратно в `LocalPlayerConfig.seed`.
- `map_ready` не паникует при отсутствии задачи; после исчерпания попыток
  отправляет `AppNavigation::OpenMainMenu`.
- `GenerationConfig` получил `Clone`.

**Файлы:**
`src/generation/mod.rs`,
`src/generation/races_generation/capitals_generation/fps_mainland_generation/flood_fill_balance.rs`,
`src/world/game_configs.rs`.

**Тесты:** `cargo test` - 226 passed; падает существующий несвязанный
`cycle_clears_at_terrain`. Добавлен тест
`rejects_map_when_a_real_player_gets_25_percent_fewer_tiles`.

## 2026-12-26 - Боссы в кодексе (sidebar)

**Задача:** добавить записи о мини-боссах в дерево кодекса и связать их с
инфо-действием на карте.

**Сделано:**

- В `Category` добавлена `Bosses`, в `GlossaryNode` -
  `Boss(PlayerRace, BossType)`; `ancestors` открывают расу и категорию.
- `info` action для `TileLayer::Boss` находит босса в `BossMap` и раскрывает
  `GlossaryNode::Boss` (в `ActionCtx` добавлены `bosses_map` и `boss_meta`).
- Sidebar: ветка `Bosses` по `BossType::ALL`, detail-страница `boss.rs` с
  базовыми характеристиками, способностями и кликабельными наградами.
- Иконки превью боссов загружаются в `Icons::bosses`.
- Добавлены локализации `bosses`, `boss_label`, названия/описания боссов и
  `rewards` в en/ru/de; `TestWorld` получил `BossMap` и `spawn_boss`.
- Тесты: `Boss` из инфо-действия раскрывает запись и категорию; тесты
  `get_top_layer` и cycle уже покрывали слой.

**Файлы:**
`src/world/ui_and_graphic_resources/in_game_ui/glossary_state.rs`,
`src/world/game_resources/data/{boss.rs,icons.rs}`,
`src/io/startup_loading/icons_loader_plugin.rs`,
`src/game/game_logic_plugin/action/action_systems/{mod.rs,info.rs}`,
`src/game/game_logic_plugin/action/action_systems/tests/{support.rs,info_tests.rs}`,
`src/ui/in_game_ui/sidebar/{tree.rs,labels.rs}`,
`src/ui/in_game_ui/sidebar/detail/{mod.rs,boss.rs}`,
`assets/locales/{en,ru,de}/main.ron`, `DEVLOG.md`.

**Тесты:** `cargo test` — 226 passed, 0 failed.

## 2026-12-26 - Слой Boss в TileLayer и выборе клетки

**Задача:** добавить боссов как отдельный слой между зданиями и юнитами,
показать их в overhead-меню/info и не сломать цикл выбора.

**Сделано:**

- В `TileLayer` добавлен вариант `Boss` (после `Building`), в `TileContent` -
  флаг `boss` и параметр в `TileContent::from_world`; верхний слой теперь
  учитывает `Boss` между `Unit` и `Building`.
- `click_router` и `army_nav` заполняют флаг босса из `BossMap`.
- `cycle_selection_system` спускается `Unit -> Boss -> Building -> Resource ->
Terrain`; переход вынесен в чистую `next_layer` и покрыт тестами.
- `manage_selected_entity` шлёт новое сообщение `RenderBoss` для подсветки
  клетки босса; `selection_renderer` рисует одиночный контур.
- Overhead: для `Boss` только `Info` (босс не принадлежит игроку), своя высота
  меню и живой info-снапшот из `BossData`/`CurrentHp`.
- Info-действие для `Boss` открывает inspected-клетку без записи в кодексе;
  Alt в keyboard router шлёт `Action::Info` для слоя босса.
- Добавлены ключи `layer_boss` в локализации en/ru/de.

**Файлы:** `src/world/components.rs`,
`src/world/events/render_selection_messages.rs`, `src/world/events/mod.rs`,
`src/world/ui_and_graphic_resources/in_game_ui/overhead_state.rs`,
`src/game/game_logic_plugin/selection/{click_router.rs,manage_selected_entity.rs}`,
`src/game/game_logic_plugin/action/selection_systems/cycle.rs`,
`src/game/game_logic_plugin/action/action_systems/info.rs`,
`src/game/game_logic_plugin/action/keyboard_router.rs`,
`src/game/renderer/selection_renderer.rs`,
`src/ui/in_game_ui/combat_phase/army_nav.rs`,
`src/ui/in_game_ui/overhead/{layout.rs,menu.rs,info.rs}`,
`assets/locales/{en,ru,de}/main.ron`, `DEVLOG.md`.

**Тесты:** `cargo test` — 225 passed, 0 failed.

**Хвосты:** запись боссов в кодексе добавлена отдельной задачей выше.

## 2026-12-26 - Баланс площадей в flood_fill_balance

**Задача:** убрать перекос площадей между расами при разбиении земли после
генерации столиц.

**Причина:** `FrontierNode` хранил снимок `claimed_count` на момент push;
регион с широким фронтом получал пачку устаревших приоритетов и успевал
забрать лишние клетки, пока другие ждали. Плюс `Ord`/`Eq` узла были
несогласованы.

**Сделано:**

- Убран `FrontierNode`; теперь у каждого владельца свой frontier-heap по BFS
  расстоянию, а глобальный `owner_heap` ключуется по актуальному размеру
  региона (устаревшие записи отбрасываются при pop).
- На каждом шаге расширяется самый маленький регион, у которого есть фронт;
  варвары по-прежнему останавливаются на `BARBARIAN_REGION_DIVISOR` и их
  оставшиеся клетки делят реальные игроки.
- Добавлены тесты: ровная земля `[75, 74, 76]` вместо `[81, 75, 69]` и
  варварский центр `[108, 10, 107]` при капе 10.

**Файлы:**
`src/generation/races_generation/capitals_generation/fps_mainland_generation/flood_fill_balance.rs`,
`DEVLOG.md`.

**Тесты:** `cargo test --quiet` — 218 passed, 0 failed.

## 2026-12-26 - Правила границ и глобальный FPS для мини-боссов

**Задача:** запретить боссам спавн у void (`None`) и на границе с чужим
государством, перевести выбор клеток на жадный furthest point sampling по всем
зданиям и уже выбранным боссам (включая другие расы), сохранив запрет боссов у
варваров и действие правил на их территорию.

**Сделано:**

- `BossPlacement`: добавлены `VOID_MARGIN = 1` и `FOREIGN_BORDER_MARGIN = 1`;
  кандидат обязан иметь в радиусе 1 только свои клетки без `None`.
- `select_globally` заменяет локальный выбор по расе: пулы кандидатов всех
  не-варварских рас перемешиваются, затем по раундам каждая раса берёт клетку
  с максимальной минимальной гекс-дистанцией до всех зданий и уже выбранных
  боссов; между любыми боссами (в том числе разных рас) держится
  `MIN_SPACING = 3`.
- Варвары по-прежнему не получают боссов, но их клетки и города участвуют в
  проверках границ, клиренса и FPS.
- Тесты обновлены и добавлены на глобальный спейсинг, void/чужую границу,
  варварские земли и детерминизм.

**Файлы:** `src/generation/boss_generation/generate_bosses.rs`, `DEVLOG.md`.

**Тесты:** `cargo test --quiet` — 216 passed, 0 failed.

## 2026-12-26 - Фреймы, загрузка и рендер трёх мини-боссов

**Задача:** сделать фреймы трёх боссов (`BossType::Attacker` — красный
острый, `Tanky` — зелёный жирный слайм, `Mana` — синий летающий ангел),
подключить загрузку ассетов и рендер по туману.

**Сделано:**

- `BossType::model_path()`/`icon_path()` в `world/game_resources/data/boss.rs`;
  модели лежат в `assets/models/bosses/{ravager,bloated_horror,arcane_colossus}.glb`,
  превью — рядом (`*.png`, `contact_sheet.png`, `README.md`).
- Новый загрузчик `io/in_game_loading/boss_assets_loader_plugin.rs`
  (`BossAssets`): грузится вместе с `BuildingAssets`, проверяется в
  `all_game_assets_loaded` и передаётся в `RenderConfig::boss_assets` через
  `app/in_game_flow.rs`.
- `FogMemory`/`TileMemory` хранят `boss: Option<BossType>`; `WorldMaps`
  получил `BossMap`, `update_fog_memory` читает боссов через `Query<&BossType>`,
  `ChunkSnapshot::bosses_differ` перестраивает только слой боссов.
- Новый `game/renderer/boss_renderer.rs`: спавн/деспавн по чанкам, масштаб
  `0.12`, поворот `45°` к камере; интегрирован в `Rendered`, `mod.rs`,
  `chunk_renderer.rs` (загрузка/выгрузка) и `refresh_visible_chunks`.
- Модели Sculta: `ravager` (рогатый красный громила с шипами, ядром и
  зазубренным клевером), `bloated_horror` (зелёный жирный слайм с пузырями,
  зубастой мордой и слюной), `arcane_colossus` (синий парящий ангел с
  многослойными крыльями, нимбом, посохом и рунным кругом).
- Тесты: существование моделей/превью, `bosses_differ` в `ChunkSnapshot`,
  направление поворота босса к камере.

**Файлы:** `src/world/game_resources/data/boss.rs`,
`src/world/game_resources/mod.rs`, `src/world/game_configs.rs`,
`src/io/in_game_loading/{mod,boss_assets_loader_plugin,game_assets_loader_plugin}.rs`,
`src/app/in_game_flow.rs`,
`src/game/renderer/{mod,boss_renderer,chunk_renderer,fog_memory}.rs`,
`assets/models/bosses/*`, `assets/models/README.md`, `DEVLOG.md`.

**Тесты:** `cargo test --quiet` — 214 passed, 0 failed.

**Хвосты:** боссы пока статичны (без анимации парения/крыльев); отдельной
иконки в UI для `BossType::icon_path` пока нет, путь только зарезервирован.

## 2026-12-26 - Ресурсы без редких спавнов и чистый радиус вокруг боссов

**Задача:** убрать генерацию редких ресурсов с карты, удалить `ResourceType`
и запретить спавн ресурсов в радиусе 2 от боссов.

**Сделано:**

- Из `generation/resource_generator/resource_generation.rs` удалены
  `generate_rare`, `RareSpawn`, выбор и расчёт силы редких ресурсов; карта
  теперь хранит только `CommonResource`.
- `ResourceMap` переведён на `Vec<Option<CommonResource>>`;
  `ResourceType` удалён из `world/game_resources/data/resource.rs`.
  `RareKind`/`RareResource` оставлены для награды боссов и инвентаря игрока.
- Добавлена проверка `ResourceWindow::BOSS_CLEARANCE = 2`: общие ресурсы не
  ставятся на клетки на расстоянии `<= 2` по гексам от любого босса
  (`BossMapNoBevy`), включая саму клетку босса.
- Обновлены потребители: `gather_entity` (только общие ресурсы), `info`
  (только `CommonResource`), `overhead/info`, `fog_memory`, AI
  (`memory`/`perception`/`planning` — убраны `rare_resources`/`known_rare`),
  тестовые хелперы и тесты.

**Файлы:** `src/generation/resource_generator/resource_generation.rs`,
`src/world/game_resources/data/resource.rs`,
`src/world/game_resources/resource_map.rs`, `src/world/rules.rs`,
`src/game/game_logic_plugin/action/action_systems/{gather_entity,info}.rs`,
`src/game/game_logic_plugin/action/action_systems/tests/{support,gather_entity_tests,info_tests}.rs`,
`src/game/game_logic_plugin/ai/{memory,perception,planning}.rs`,
`src/game/renderer/fog_memory.rs`, `src/ui/in_game_ui/overhead/info.rs`.

**Тесты:** `cargo test --quiet` — 211 passed, 0 failed.

**Хвосты:** `RaceAssets::resources` ещё содержит слоты под старые редкие
ресурсы (индексы 3..6), UI-кодекс/локализация для `RareKind` и инвентарь
остались; награды боссов `BossReward` пока не выдаются.

## 2026-12-26 - Генерация мини-боссов и их сигнатуры

**Задача:** добавить генерацию мини-боссов (по `design/building_tree.md`)
после зданий и до ресурсов, с тремя архетипами и сигнатурами в `world`.

**Сделано:**

- В `world/game_resources/data/boss.rs` добавлены `BossType` (Attacker,
  Tanky, Mana), `AttackPattern`, `BossBasicAttack`, `BossAbility`,
  `BossTrigger`, `BossReward`, `BossData` и ECS-бандл `Boss`.
  `BossData::from_type` описывает три архетипа:
    - `Attacker` — сильная одиночная базовая атака, атаки Diagonal/Sides/Star,
      самобафф `DamageBuff`, триггер на 30% HP с `DamageBuff`;
    - `Tanky` — 1200 HP, слабая область с `SustainedDamage`, способность с DoT,
      постепенный отхил `Heal`, триггер на 30% HP с `Heal`;
    - `Mana` — линейные атаки, AoE-ульта с длинным КД, `Silence` по врагам и
      сам `Stun` на 2 хода после ульты, без триггера.
      Награды: AttackScroll+RevealScroll / Food+Gold / ManaScroll+HealScroll.
- Новый модуль `generation/boss_generation/generate_bosses.rs`:
  `BossMapNoBevy` ищет клетки своей расы (по `biome.id`) минимум в 3 шагах
  от всех зданий с fallback 2, не ближе 1 клетки к границе карты, с
  минимальным шагом 3 между боссами одной расы. Желаемое число зависит от
  размера карты (1/2/3); если одной расе влезает меньше, все расы урезаются
  до общего минимума. Тип босса выбирается случайно, детерминированно от
  seed (отдельный RNG-поток).
- `generation/mod.rs`: генерация боссов вызывается сразу после `BuildingMapNoBevy`
  и до `ResourceMap`; `BossMapNoBevy` входит в `GeneratedMapResources` и
  спавнится в ECS-сущности с ресурсом `BossMap`.
- `ResourceMap::new` принимает `&BossMapNoBevy` и не ставит ресурсы на клетки
  боссов; добавлено `world/game_resources/boss_map.rs`.

**Файлы:** `src/world/game_resources/data/boss.rs`,
`src/world/game_resources/data/mod.rs`,
`src/world/game_resources/boss_map.rs`,
`src/world/game_resources/mod.rs`,
`src/generation/boss_generation/{mod.rs,generate_bosses.rs}`,
`src/generation/mod.rs`,
`src/generation/resource_generator/resource_generation.rs`.

**Тесты:** `cargo test --quiet` — 210 passed, 0 failed.

**Хвосты (следующий шаг):**

- Рендер и туман: `BossMap` пока не подключён к `WorldMaps`, рендереру,
  selection/census/fog memory; у боссов нет мешей и иконок.
- Бой и AI: `Boss` не является `CombatUnit`, не участвует в `simulation`/`ai`,
  `AttackPattern`, `self_debuffs` и `BossTrigger` (30% HP) пока не
  обрабатываются в `affect`/`update_world`; нет ходов боссов и выдачи наград
  `BossReward` после смерти.
- UI: нет карточки босса/кодекса/локализации; артефакты и реликвии не
  делались (по ТЗ пока без них).
- Онлайн: сервер должен возвращать поле `bosses` в `GeneratedMapResources`.
- Баланс чисел и выбор типа босса оставлены черновыми (тип пока случайный).

## 2026-12-26 - Edge scroll камеры и звёздный фон

**Задача:** подключить `CameraConfig::edge_scroll_enabled` / `edge_scroll_speed`,
убрать clippy-предупреждения в камере и фоне, закоммитить камеру вместе с
`background.rs`.

**Сделано:**

- В `game/camera_plugin/camera.rs` добавлена прокрутка камеры у краёв окна
  (отключена при курсоре над UI), чистая функция `edge_scroll_direction` с
  unit-тестами, скорость масштабируется `sqrt(zoom)` и `delta_secs`.
- В `game/renderer/background.rs` свёрнут вложенный `if` (clippy
  `collapsible_if`).
- Вместе с фоном добавлен шейдер `assets/shaders/star_background.wgsl`.

**Файлы:** `src/game/camera_plugin/camera.rs`,
`src/game/renderer/background.rs`, `assets/shaders/star_background.wgsl`.

**Тесты:** `cargo test` — 202 passed.

## 2026-12-26 - Открытие зданий и юнитов за науку, статусы нод и zoom/pan деревьев

**Задача:** добавить `Action::Unlock` для зданий/юнитов, гейтить ими постройку и наём
за науку, раскрасить ноды деревьев по статусу исследования, показать реальное число
уровней юнитов расы и добавить скролл/перетаскивание деревьев.

**Сделано:**

- В `game_resources/data/building.rs` добавлены `BuildingType::unlock_science()`
  (цены науки для 19 зданий дерева, 0 для городов/экономики) и
  `BuildingType::tree_parent()` (родитель в дереве).
- В `game_resources/data/unit.rs` добавлены `UnitType::unlock_science(level)`
  (базовая цена по типу × уровень), `UnitLevel::ALL`, `PartialOrd/Ord` и
  `UnitsData::level_count()` по числу способностей расы (1 тип с 3 уровнями,
  остальные с 2).
- `PlayerData` хранит `unlocked_buildings` и `unlocked_units`; стартово открыты
  бесплатные здания и строитель, добавлены `building_unlocked`,
  `unit_level_unlocked`, `next_unit_level`.
- В `world/events/action_messages.rs` добавлены `Action::Unlock { target }` и
  `UnlockTarget::{Building, Unit}`; новый обработчик
  `action_systems/unlock.rs` проверяет родителя/предыдущий уровень, стоимость науки и
  списывает науку. `build_entity` и `spawn_unit` теперь требуют открытия; UI
  `availability.rs` тоже показывает слоты недоступными.
- UI деревьев: `NodeStatus` (`Unlocked` — насыщенный зелёный с иконкой,
  `Available` — жёлтый с иконкой, `Locked` — серый без иконки); клик по ноде открывает
  popup с ценой открытия, а «Подтвердить» шлёт `Action::Unlock`. Древо юнитов строит
  количество нод по `UnitsData::level_count`, позиции подстраиваются под 2/3 уровня.
- Добавлены `TreeViewState` (zoom 0.6–2.6, pan ±700) и `TreeCanvas`; колесо мыши
  масштабирует, зажатая ЛКМ тянет канвас по четырём направлениям, `sync_tree_view`
  применяет transform без пересборки экрана. Экран пересобирается при изменении
  открытых зданий/юнитов у локального игрока.
- Локализация: `stat_unlock_cost` добавлен в `ru/en/de`.

**Файлы:** `src/world/game_resources/data/{building,unit}.rs`,
`src/world/game_configs.rs`, `src/world/events/action_messages.rs`,
`src/game/game_logic_plugin/action/action_systems/{mod,unlock,build_entity,spawn_unit}.rs`,
`src/game/game_logic_plugin/action/action_systems/tests/{mod,support,unlock_tests}.rs`,
`src/ui/in_game_ui/right_panel/skills/availability.rs`,
`src/ui/in_game_ui/tech_tree/{state,layout,widgets,building,unit,screen,popup,mod}.rs`,
`src/ui/in_game_ui/mod.rs`, `assets/locales/{ru,en,de}/main.ron`, `DEVLOG.md`.

**Тесты:** `cargo test --quiet` — 200 passed, 0 failed. Добавлены тесты на
`unlock_science`/`tree_parent`, стартовые открытия, `Action::Unlock` (наука,
предусловия, идемпотентность, запрет постройки/найма до открытия, 2/3 уровня),
раскладку нод и clamp/reset zoom/pan.

**Хвосты:** ИИ пока не отправляет `Action::Unlock` и не исследует дерево; цены науки
и стартовые открытия — черновые. Кнопка «Подтвердить» для закрытой ноды
отправляет `Action::Unlock`, который молча отклоняется обработчиком.

## 2026-12-26 - Полноэкранные древа зданий и юнитов

**Задача:** сделать древо зданий по `design/building_tree.md` в стиле Polytopia,
древо юнитов по уровням, всплывающее окно с подтверждением и описанием, и две
кнопки открытия деревьев над кнопкой завершения хода.

**Сделано:**

- Новый модуль `src/ui/in_game_ui/tech_tree/`: `state.rs` (`TechTreeState`,
  `TreeKind`, `TreeNodeId`), `layout.rs` (координаты и связи 19 зданий, 3 линии
  по 3 уровня для боевых архетипов, геометрия линий), `building.rs`, `unit.rs`,
  `widgets.rs` (узлы-круги, линии, подписи), `popup.rs` (модалка с описанием,
  характеристиками навыка и кнопками «Закрыть»/«Подтвердить»), `screen.rs`
  (полноэкранный оверлей, кнопки открытия, пересборка по состоянию).
- В центре древа зданий — иконка расы; четыре корня (Сторожевая башня, Опорный
  лагерь, Дорога, Источник маны) соединены с центром, остальные 15 зданий — с
  родителями. Города и экономические здания в древо не входят.
- Древо юнитов: 3 горизонтальные линии (`DamageDealer`, `Support`, `Skill`) по
  3 узла уровней; иконки архетипов берутся из `Icons`. Строитель без уровней
  в дерево не добавлен.
- Две кнопки «Древо зданий»/«Древо юнитов» добавлены в правую панель над
  next-turn кнопкой; `Esc` закрывает попап, затем дерево, затем остальные
  оверлеи. `sync_tree_screen` пересобирает экран при изменении состояния.
- Добавлены локализационные ключи `confirm`, `section_new_skill`,
  `stat_build_cost` в `ru/en/de`; `UnitLevel` получил `PartialEq/Eq/Hash` и
  `ALL`; `sidebar::{catalog,labels}` открыты для переиспользования.

**Файлы:** `src/ui/in_game_ui/tech_tree/*`,
`src/ui/in_game_ui/{mod.rs,right_panel/panel.rs,hud/escape.rs,sidebar/mod.rs}`,
`src/world/game_resources/data/unit.rs`, `assets/locales/{ru,en,de}/main.ron`,
`DEVLOG.md`.

**Тесты:** `cargo test --quiet` — 188 passed, 0 failed. Добавлены тесты раскладки
(покрытие 19 зданий, связность и отсутствие пересечений, 3×3 узлов юнитов) и
переходов состояния `TechTreeState`.

**Хвосты:** кнопка «Подтвердить» пока только закрывает попап; механика открытия
типов зданий/навыков через науку и золото не подключена. Иконки юнитов в узлах
временные (архетипные из `Icons`) до появления отдельных иконок уровней.

## 2026-12-25 - Иконки веток, новый layout helper-панели и окно зданий

**Задача:** нарезать `assets/core/shared/icons/picture.jpeg` на иконки веток без
подписей, подключить их загрузку, переделать правую панель helper-а под новый
layout, перенести Gather в overhead-меню и добавить окно зданий выбранной ветки.

**Сделано:**

- Добавлен скрипт `scripts/split_picture_icons.py` (Pillow): сам находит полосу
  рисунков над подписями, режет её по столбцам, удаляет белый фон flood-fill'ом
  с сохранением внутренних белых деталей, сглаживает край и сохраняет
  прозрачные `256x256` PNG в `assets/core/shared/icons/branches/`
  (`eye_and_will`, `paths`, `war`, `support`, `economy`).
- В `BuildingBranch` добавлены `TREE_BRANCHES`, `buildings()`, `icon_path()` и
  `ECONOMY_BUILDINGS`; `Icons` хранит `branches: HashMap<BuildingBranch, Handle<Image>>`
  и `branch_image()`, `icons_loader_plugin` грузит иконки веток и проверяет их
  наличие в тесте.
- Правая панель helper-а: слева иконка экономики под двумя кнопками-заглушками
  «Unit Tree»/«Building Tree», справа 2×2 иконок веток (око и воля, пути, война,
  поддержка). Кнопка Gather из панели убрана.
- `Gather` перенесён в `OverheadAction` для helper-а (`HELPER_ACTIONS =
[Delete, Gather, Info]`); кнопка использует общую иконку, гаснет, если
  helper не может собрать ресурс на своей клетке (`world::rules::can_helper_gather`),
  и по клику сразу шлёт `Action::Gather`.
- Новый модуль `right_panel/branches.rs`: нажатие на иконку ветки открывает/закрывает
  окно над правой панелью с иконками зданий ветки (экономика 4, война 4, остальные
  по 5). Слоты зданий переиспользуют `CommandSlot`/`SlotKind::Build`, поэтому
  доступность, перечёркивание и постройка работают по общим правилам `build_entity`.
- Удалён мёртвый `SlotKind::Gather`/`SlotClick::Gather`; `CommandContext` больше не
  держит `ResourceMap`.

**Файлы:** `scripts/split_picture_icons.py`,
`assets/core/shared/icons/branches/*.png`,
`src/world/game_resources/data/{building,icons}.rs`, `src/world/rules.rs`,
`src/world/ui_and_graphic_resources/in_game_ui/overhead_state.rs`,
`src/io/startup_loading/icons_loader_plugin.rs`,
`src/ui/in_game_ui/{mod.rs,overhead/{buttons,menu,popup}.rs,right_panel/{mod,panel,branches}.rs,right_panel/skills/{mod,components,spawn,view,availability}.rs}`,
`DEVLOG.md`.

**Тесты:** `cargo test --quiet` — 182 passed, 0 failed. Добавлены тесты на
`BuildingBranch::TREE_BRANCHES`/`buildings()`, `can_helper_gather`, состав
helper-действий overhead и существование файлов иконок веток. `sync_branch_window`
разведён `Without<BranchGroup>` на окно и группы, чтобы не было конфликта
`Queries` по `Node`; в `split_picture_icons.py` поправлены типы Pillow и убран
`__pycache__`, а `__pycache__/`/`*.pyc` добавлены в `.gitignore`.

**Хвосты:** кнопки древ юнитов и зданий пока визуальные заглушки без обработчика;
окно ветки показывает только иконки зданий, без названий/стоимости.

## 2026-12-25 - Общие иконки и модели зданий, удаление уникального здания

**Задача:** вынести общие иконки и 3D-модели зданий из расовых данных в
отдельные ресурсы, подключить новые модели из `assets/models`, оставить
per-race только капитал/захваченный город и иконки скиллов, удалить
`UniqueRaceBuilding`.

**Сделано:**

- `UiRaceData` теперь хранит только описание/пути расы, иконки скиллов и
  `capital`/`captured_city`; общие gather- и building/unit-иконки убраны.
- Добавлен `Icons` (`world/game_resources/data/icons.rs`), он хранится полем
  `UiConfig::icons`: общие иконки юнитов, gather и всех зданий, кроме
  `Capital`/`CapturedCity`; иконки зданий временно берутся из
  `assets/models/previews/*.png` через `BuildingType::icon_path()`.
  Загрузка иконок вынесена в `io/startup_loading/icons_loader_plugin.rs`.
- Общие модели зданий вынесены в `io/in_game_loading/building_assets_loader_plugin.rs`
  (`BuildingAssets`) и через `BuildingType::shared_model_path()` подключены к
  `RenderConfig` как `HashMap<BuildingType, Handle<WorldAsset>>`; в `RaceAssets`
  остались только `capital` и `captured_city`, биомы без `water` (3 материала).
- `buildings_data_loader_plugin` убран из `startup_loading/mod.rs`, код файла
  пока не удалялся.
- `FogMemory` хранит `BuildingVisual { race, building_type }`; рендерер берёт
  модель из `BuildingAssets` либо из расовых ассетов для городов.
- Удалён `UniqueRaceBuilding` из логики, UI, локализации, манифестов,
  `visual.ron` и `building_data.ron`.
- Общие иконки перенесены в `assets/core/shared/icons/`; заготовки
  `capital.png`/`captured_city.png` лежат в расовых `building_icons/`, дубли
  удалены. `building_data.ron` всех рас теперь пустые `BuildingsData([])`.
- Добавлены тесты на парсинг манифестов/`visual.ron` и существование всех
  путей к иконкам и моделям.

**Файлы:** `src/world/game_resources/data/{icons,visual_race_data,ui_race_data,building,unit,biome}.rs`,
`src/world/game_configs.rs`,
`src/io/{startup_loading/{icons_loader_plugin,ui_assets_loader_plugin,mod},in_game_loading/{building_assets_loader_plugin,game_assets_loader_plugin,mod}}.rs`,
`src/app/{in_game_flow,startup_flow}.rs`, `src/game/renderer/{fog_memory,buildings_renderer}.rs`,
`src/ui/in_game_ui/**`, `src/game/game_logic_plugin/action/rules/spawn_rules.rs`,
`assets/core/**`, `assets/locales/*/main.ron`, `DEVLOG.md`.

**Тесты:** `cargo test --quiet` — 179 passed, 0 failed.

**Хвосты:** `capital.png`/`captured_city.png` пока одинаковые заглушки во всех
расах (взяты из старых силуэтов); иконки общих зданий — временные превью из
`assets/models/previews/`. `buildings_data`/`building_data.ron` больше не
используются логикой уникального здания, но загрузка оставлена как хвост для
последующей чистки.

## 2026-12-25 - Базовые здания вне дерева в Sculta

**Задача:** добавить стартовые фреймы базовых зданий из `BuildingType`, которых
нет в `design/building_tree.md` (кроме уникальных `Capital`/`CapturedCity`).

**Сделано:**

- Сгенерированы ещё 5 моделей `.glb` в том же масштабе и стиле:
  `barbarian_city` (золото/войска), `house` (жильё), `medium_building`
  (ветряная мельница, еда), `large_building` (казначейство, золото),
  `research_center` (обсерватория-библиотека, наука).
- `barbarian_city`: частокол, рогатые ворота с клыками и черепом, большой зал,
  костёр, хижины по бокам, сундук с золотом.
- `medium_building`: башня-мельница с четырьмя крыльями, грядкой зерна и
  мешками; `large_building`: портик с колоннами, монета на фронтоне, сундук
  с монетами; `research_center`: купол, армиллярная сфера, эмблема книги.
- Обновлены `assets/models/previews/*.png` и общий `contact_sheet.png` (24 модели),
  карта моделей в `assets/models/README.md` пополнена новым разделом.
- `Capital` и `CapturedCity` намеренно не делались — будут уникальными для рас.

**Файлы:** `assets/models/{barbarian_city,house,medium_building,large_building,research_center}.glb`,
`assets/models/previews/*`, `assets/models/README.md`, `DEVLOG.md`.

**Тесты:** `cargo test --quiet` — 174 passed, 0 failed (Rust-код не менялся).

**Хвосты:** интеграция `BuildingType -> .glb` в рендерер пока не сделана;
`medium_building`/`research_center` в той же светлой палитре, что и `house`,
`large_building` — тёмный камень с золотом; при желании можно подогнать
насыщенность материалов на следующей итерации.

## 2026-12-25 - Первые фреймы зданий в Sculta

**Задача:** сгенерировать стартовые low-poly фреймы всех 19 зданий из
`design/building_tree.md` в `assets/models`.

**Сделано:**

- Сгенерированы 19 моделей `.glb` (по одной Standard-версии на тип):
  `watchtower`, `beacon`, `dark_idol`, `protection_totem`, `ward`, `road`,
  `bridge`, `teleport_gate`, `fortification`, `wall`, `field_camp`, `mine`,
  `rally_point`, `forge`, `mana_source`, `mana_accumulator`,
  `soul_collector`, `infirmary`, `mana_shield`.
- Единый масштаб под `BuildingsRenderer` (`0.07`): основание 10–16 единиц,
  низ на `Y = 0`, glTF Y-up; материалы встроены в GLB без внешних текстур.
- Добавлены изометрические превью `assets/models/previews/*.png` и общий
  контактный лист `previews/contact_sheet.png`.
- Добавлена карта моделей `assets/models/README.md` (ветки, назначение,
  габариты, заметки по правкам).
- Уровни Advanced/Complex и подключение к `BuildingType`/рендереру пока не
  делались — это следующие шаги после правок по фреймам.

**Файлы:** `assets/models/*.glb`, `assets/models/previews/*`,
`assets/models/README.md`, `DEVLOG.md`.

**Тесты:** `cargo test --quiet` — 174 passed, 0 failed (Rust-код не менялся;
в выводе остались прежние предупреждения о неиспользуемых полях/методах).

**Хвосты:** модели не подключены к игровым данным; `fortification` и
`wall`/`watchtower` вышли самыми тёмными по каменной палитре — при желании
можно осветлить на следующей итерации.

## 2026-12-24 - Анимация расхода тумана и .wgsl в gitignore

**Задача:** плавно растворять туман при открытии клеток и разрешить `.wgsl` в git.

**Сделано:**

- `fog_renderer.rs`: `FogCloud` хранит целевую и текущую маски; каждый кадр
  текущая плавно идёт к целевой (`advance_fog_mask`) с разной скоростью по
  текселам (`fog_texel_speed`), текстура обновляется только пока идёт
  анимация. В `FogMaterial` добавлен uniform `anim` со временем.
- `fog_cloud.wgsl`: шум разбивки облака дрейфует по локальному вектору ветра,
  зависящему от позиции, поэтому туман расходится в разные стороны.
- `.gitignore`: добавлен `!assets/**/*.wgsl` рядом с `.ron`.
- Добавлены тесты на шаг анимации маски и разброс скоростей.

**Файлы:** `src/game/renderer/fog_renderer.rs`, `assets/shaders/fog_cloud.wgsl`, `.gitignore`.

**Тесты:** `cargo test --quiet` - 174 passed, 0 failed; `cargo fmt`.

## 2026-12-24 - Фикс невидимых колец выделения на гексах

**Задача:** кольца выделения не отображались после отката к гексагонам.

**Сделано:**

- `selection_renderer.rs`: меш кольца собирается в XY-плоскости и
  поворачивается `hex::flat_top_rotation()`, из-за чего старый winding давал
  нормаль вниз; backface culling скрывал кольцо. Перевёрнут порядок вершин.
- Добавлен тест `selection_ring_faces_the_top_down_camera`, проверяющий, что
  нормаль кольца после поворота направлена вверх (+Y).

**Файлы:** `src/game/renderer/selection_renderer.rs`.

**Тесты:** `cargo test --quiet` - 172 passed, 0 failed; `cargo fmt`.

## 2026-12-24 - Откат парящих островов к гексагонам

**Задача:** убрать эксперимент с плавающими островами и цепями с `main`,
сохранив архив, fog-cloud шейдер, 2D-фон звёзд, кольца выделения и
незакоммиченные правки `game_logic_plugin`.

**Сделано:**

- Создана ветка `archive/floating-islands` с полным состоянием эксперимента
  (острова, цепи, `island.wgsl`, `terrain_mesh.rs`, `terrain_material.rs`,
  текстура камня, модели `assets/models/terrain/*`).
- `terrain_renderer.rs`, `io/game_assets_loader_plugin.rs`,
  `world/game_resources/data/{biome.rs,visual_race_data.rs,mod.rs}`,
  `world/game_configs.rs`, `app/in_game_flow.rs`, `Cargo.toml`/`Cargo.lock` и
  `visual.ron` возвращены к гексагональному состоянию из `HEAD`.
- `renderer/mod.rs` и `chunk_renderer.rs` пересобраны: per-chunk гексагональный
  террейн, но глобальное fog-облако сохранено.
- `fog_renderer.rs`, `fog_memory.rs`, `fog_cloud.wgsl` оставлены как в
  эксперименте; `renderer/background.rs` и `star_background.wgsl` сохранены.
- `selection_renderer.rs` адаптирован под гексы: кольцо из 6 сегментов,
  поворот `hex::flat_top_rotation`, радиус `hex::circumradius`; шейдер
  `selection_ring.wgsl` сохранён.
- `game_logic_plugin` и `render_selection_messages`/`RenderSelectionClear` не
  откатывались.

**Файлы:** `src/game/renderer/{mod.rs,chunk_renderer.rs,selection_renderer.rs,terrain_renderer.rs,background.rs}`, `src/game/renderer/{fog_renderer.rs,fog_memory.rs}`, `src/game/camera_plugin/camera.rs`, `src/main.rs`, `src/world/events/{mod.rs,render_selection_messages.rs}`, `assets/shaders/{fog_cloud,star_background,selection_ring}.wgsl`.

**Тесты:** `cargo test --quiet` - 171 passed, 0 failed; `cargo fmt`.

**Хвосты:** `island.wgsl`, модели острова/цепи и текстура камня удалены из
рабочего дерева `main` и доступны в `archive/floating-islands`.

## 2026-12-24 - Рваные острова, каменный конус и микс цветов

**Задача:** исправить оторванную верхушку у островов, сделать силуэт
естественным, добавить детали/шероховатость, каменную текстуру для конуса,
укоротить конус и увеличить длину цепей.

**Сделано:**

- Причина отрыва верхушки: шейдер `island.wgsl` отбрасывал фрагменты по
  радиусу, из-за чего боковая стенка конуса вырезалась ниже крышки, а сам
  `island.glb` имел полу-крышки. GLB-остров больше не используется.
- `terrain_mesh.rs`: процедурный unit-меш острова — рваный контур
  (`contour_radius`, лопасти/выемки), бугристый верх с 4 кольцами, каменный
  конус из 6 уровней с рельефным сужением, нижняя крышка; нормали считаются
  автоматически. Добавлен меш кольца выделения по тому же контуру.
- `terrain_renderer.rs`: радиусы уменьшены до `0.20/0.26/0.31`, глубина
  ограничена `0.30/0.42/0.56` `tile_size`; у каждого тайла детерминированный
  поворот острова; цепи цепляются за фактический рваный край
  (`island_edge_radius`), а не за описанную окружность.
- `terrain_material.rs`: материал получил `rock_texture`
  (`assets/textures/dark_rock_02_diff_1k.jpg`) с repeat/linear сэмплером и
  общий процедурный `island_mesh`.
- `island.wgsl`: доминирующий цвет биома смешивается с hue-shifted акцентом,
  землёй и светлыми пятнами; верх получает шумовой рельеф нормалей и
  переменную шероховатость; конус рисуется трипланарным семплингом каменной
  текстуры; студийное направленное освещение.
- `selection_ring.wgsl`/`selection_renderer.rs`: обводка использует UV
  кольцевого меша и тот же поворот, что и остров, без старого `hex_center`.
- `Cargo.toml`: включена фича Bevy `jpeg` (иначе `dark_rock_02_diff_1k.jpg`
  не грузится, материал не создаёт bind group и острова не рисуются).
- `TerrainAssets`/`in_game_loading`: убрана загрузка `island.glb`.
- Тесты: рваный контур, объём/нормали меша, совпадение кромки с контуром,
  UV кольца, ограничение глубины конуса, больший зазор, детерминизм
  поворота/края.

**Файлы:** `Cargo.toml`, `Cargo.lock`, `src/game/renderer/terrain_mesh.rs`,
`src/game/renderer/terrain_renderer.rs`,
`src/game/renderer/terrain_material.rs`,
`src/game/renderer/selection_renderer.rs`, `src/game/renderer/mod.rs`,
`assets/shaders/island.wgsl`, `assets/shaders/selection_ring.wgsl`,
`src/world/game_resources/data/terrain_visual_data.rs`,
`src/io/in_game_loading/game_assets_loader_plugin.rs`.

**Тесты:** `cargo test --quiet` - 182 passed, 0 failed; `cargo fmt`. Оба
шейдера дополнительно прогнаны через `naga` (parse + validate) - ошибок нет.

**Хвосты:** визуальный тюнинг яркости камня и микса цветов нужно проверить
запуском игры (в sandbox нет GPU/окна).

## 2026-12-24 - Больше расстояние между островами и толще цепи

**Задача:** увеличить зазор между соседними островами, не сужая цепь при
изменении её длины, и сделать цепи крупнее.

**Сделано:**

- `terrain_renderer.rs`: радиусы островов уменьшены до `0.24/0.32/0.38`
  `tile_size`, поэтому между соседними островами остаётся заметный зазор
  (в т.ч. между двумя Large).
- Масштаб цепи разделён на длину и толщину: длина по-прежнему равна зазору
  (`gap / CHAIN_MESH_LENGTH`), а толщина задаётся фиксированно от `tile_size`
  (`CHAIN_WIDTH_FACTOR = 0.12`) и не зависит от длины цепи.
- Добавлены тесты на гарантированный зазор между Large-островами и на
  независимость толщины цепи от её длины.

**Файлы:** `src/game/renderer/terrain_renderer.rs`.

**Тесты:** `cargo test --quiet` - 176 passed, 0 failed.

## 2026-12-24 - Сид звёздного фона привязан к сиду партии

**Задача:** звёздный фон выглядел одинаково при разных сидах.

**Сделано:**

- `background.rs`: `params.y` больше не захардкожен в `0.0`; сид берётся из
  `ConfigType::game_mode` (`LocalPlayerConfig::seed`) и перемешивается
  `hash_seed`, чтобы соседние сиды давали разные небеса. Для онлайн-режима без
  общего сида используется случайный сид на сессию.
- `sync_star_background` перечитывает сид при смене (регенерация мира) и
  обновляет только поля сида, сохраняя яркость.
- `star_background.wgsl`: 32-битный salt передаётся двумя точными 16-битными
  половинами (`params.z`/`params.w`) вместо `round(seed * 1000)`.
- Добавлены unit-тесты на стабильность и различие параметров по сиду.

**Файлы:** `src/game/renderer/background.rs`, `assets/shaders/star_background.wgsl`.

**Тесты:** `cargo test --quiet` - 174 passed, 0 failed; `cargo fmt --check` без
замечаний.

## 2026-12-24 - Этап 4: выделение тайлов (достижимость, control radius, обводка)

**Задача:** показывать обводку верхней части острова по `Render*`
сообщениям: достижимые клетки для своего юнита, `control_radius` для здания,
одиночный тайл в остальных случаях.

**Сделано:**

- `RenderUnit`/`RenderBuilding` расширены полем `tiles`, добавлено сообщение
  `RenderSelectionClear`.
- `selection/highlight_rules.rs`: расчёт достижимых клеток (стоимость биомов,
  очки движения, туман, занятые клетки, стены как непроходимые) и клеток
  `control_radius` (только исследованные острова, без void/`Ground`).
- `manage_selected_entity` считает подсветку для своих юнитов (плюс свои
  телепорт-ворота) и зданий, для остальных слоёв — один тайл; очистка шлёт
  `RenderSelectionClear`.
- Новый шейдер `assets/shaders/selection_ring.wgsl` повторяет рваный контур
  острова и рисует светящееся кольцо цвета типа выделения.
- `selection_renderer.rs`: 9 материалов (3 типа × 3 размера биома), плоский
  диск-оверлей над верхом острова, пересборка подсветки по сообщениям.

**Файлы:** `src/world/events/render_selection_messages.rs`,
`src/world/events/mod.rs`, `src/game/game_logic_plugin/selection/highlight_rules.rs`,
`src/game/game_logic_plugin/selection/manage_selected_entity.rs`,
`src/game/game_logic_plugin/selection/mod.rs`,
`src/game/game_logic_plugin/action/rules/mod.rs`,
`src/game/renderer/selection_renderer.rs`, `src/game/renderer/mod.rs`,
`assets/shaders/selection_ring.wgsl`.

**Тесты:** `cargo test --quiet` - 171 passed, 0 failed; WGSL проверен naga
(`selection_ring.wgsl` OK).

**Хвосты:** подсветка обновляется по смене выбранного тайла (апгрейд здания
без перевыбора не пересчитает радиус); возможна задержка в 1 кадр между
сообщением и перерисовкой.

## 2026-12-24 - Этап 3: звёздный 2D-фон

**Задача:** статичный полноэкранный шейдер фона со звёздами и bloom.

**Сделано:**

- `background.rs`: отдельная `Camera2d` с `order: -1`, `clear_color` ночного
  неба, `Bloom`; квадратный fullscreen-квад с `StarBackgroundMaterial`,
  синхронизация размера с окном.
- `star_background.wgsl`: процедурные слои звёзд (без времени и движения),
  туманность, яркость > 1 для bloom.
- `MainCamera` получил `IsDefaultUiCamera`; `sync_camera_clear_color` включает
  `ClearColorConfig::None` только в `InGameRenderer`, а вне игры возвращает
  очистку, чтобы меню снова рисовалось через оставшуюся камеру.

**Файлы:** `src/game/renderer/background.rs`, `src/game/renderer/mod.rs`,
`src/game/camera_plugin/camera.rs`, `assets/shaders/star_background.wgsl`.

**Тесты:** `cargo test --quiet` - 171 passed, 0 failed; WGSL проверен naga
(`star_background.wgsl` OK).

## 2026-12-24 - Этап 2: единое облако тумана на шейдере

**Задача:** заменить per-tile fog-плоскости единым облаком; туман должен
закрывать и `None`-тайлы, обновляться при изменении видимости.

**Сделано:**

- `fog_renderer.rs` переписан: одна плоскость над картой, `FogMaterial`
  (границы мира + текстура маски `256×256`), `FogCloud` ресурс,
  `build_fog_texture_data` (мир -> ближайший hex -> explored mask).
- Текстура пересобирается системой `update_fog_cloud_texture` только при
  изменении `FogMap`; `FogBounds` покрывает все центры тайлов и крайние гексы.
- `fog_cloud.wgsl`: мягкие рваные облака по маске + fbm-шум, alpha blend.
- Удалены per-chunk fog-меши, `SpawnedFogMeshes`, поле `Rendered::fog`,
  `ChunkSnapshot::explored`/`fog_differs`; чанковый стриминг больше не
  занимается туманом.

**Файлы:** `src/game/renderer/fog_renderer.rs`, `src/game/renderer/mod.rs`,
`src/game/renderer/chunk_renderer.rs`, `src/game/renderer/fog_memory.rs`,
`assets/shaders/fog_cloud.wgsl`.

**Тесты:** `cargo test --quiet` - 171 passed, 0 failed;
`assets/shaders/fog_cloud.wgsl` проверен naga (OK); добавлены тесты на
`FogBounds` и маску тумана (включая void).

**Хвосты:** туман статичный (без анимации); при смене размера карты в
рантайме границы облака нужно пересобирать (сейчас debug-регенерация
сохраняет размер).

## 2026-12-24 - Этап 1: парящие острова, цепи и terrain-шейдер

**Задача:** заменить визуал карты на парящие конусные острова с плоским верхом,
соединённые чёрными цепями; убрать воду; 3 размера биомов + пустота;
локальный шум и рваные круглые границы; раса даёт только палитру.

**Сделано:**

- Sculta: созданы и экспортированы `assets/models/terrain/island.glb`
  (конус, радиус 1, верх в `y=0`, низ в `y=-1`) и `chain.glb`
  (цепь вдоль X, длина ~1).
- `TerrainAssets` в `world`: handle'ы мешей острова и цепи; загружаются в
  `game_assets_loader_plugin.rs` через `GltfAssetLabel::Primitive` и ожидаются
  `game_assets_ready`. `RenderConfig` получил `terrain_assets`.
- `RaceAssets::biomes` теперь `[Color; 3]` (палитра Small/Medium/Large); поле
  `water` удалено из `RawRaceAssets` и всех `visual.ron`.
- `terrain_material.rs`: unlit `IslandMaterial` с цветом и параметрами
  (tile size, радиус, глубина, seed), материалы per race × biome.
- `terrain_renderer.rs`: каждый тайл — конусный остров с масштабом по биому
  (0.30/0.40/0.48 tile_size, глубина 0.60/0.95/1.40); `None`/`Ground` не
  рисуются; цепи между краями всех соседних островов, каждая пара один раз
  (по меньшему row-major индексу); чёрный unlit `StandardMaterial`.
- `island.wgsl`: ближайший hex-центр по world XZ, fbm-шум для рваного
  круглого контура (`discard`), затемнение конуса и вариация цвета.
- `BiomeType::index()` стал 0..2; `hex::flat_top_rotation` больше не
  используется рендером.

**Файлы:** `assets/models/terrain/{island,chain}.glb`,
`assets/shaders/island.wgsl`, `assets/core/races/*/visual.ron`,
`src/world/game_resources/data/{biome.rs,visual_race_data.rs,terrain_visual_data.rs,mod.rs}`,
`src/world/game_configs.rs`, `src/app/in_game_flow.rs`,
`src/io/in_game_loading/game_assets_loader_plugin.rs`,
`src/game/renderer/{terrain_renderer.rs,terrain_material.rs,mod.rs,chunk_renderer.rs,fog_memory.rs}`.

**Тесты:** `cargo test --quiet` - 171 passed, 0 failed; `island.wgsl` проверен
naga (OK); добавлены тесты на порядок размеров островов, отсутствие перекрытия
соседей и геометрию цепи.

**Хвосты:** цепь на границе чанков принадлежит чанку острова с меньшим
индексом; при несинхронной выгрузке чанков возможен висящий конец;
внешний вид шейдеров не проверялся запуском окна.

## 2026-12-22 - Тесты для всех action_systems + найденные баги

**Сделано:**

- Добавлен тестовый модуль `src/game/game_logic_plugin/action/action_systems/tests/`
  (harness `support.rs` + отдельные файлы по системам).
- Покрыты: `affect`, `build_entity`, `delete`, `end_turn`, `fog_update`,
  `gather_entity`, `info`, `move_entity`, `spawn_unit`, `update_world`,
  `upgrade_entity`, `effects` и `action_router`: успешные кейсы, чужие
  юниты/здания, границы карты, нехватка золота/маны/зарядов, занятые клетки,
  туман, телепорт-ворота, мины, ауры, кулдауны, баффы/дебаффы и экономика.
- В `notes.md` добавлена заметка о временном `None => true` в
  `handle_is_loaded` (файл в `.gitignore`).

**Найдено тестами и исправлено:**

1. `gather_entity`: при сборе редкого ресурса заряд списывался дважды
   (лишний `build_gather_points -= 1` внутри ветки `Rare`).
2. `gather_entity`: строитель с 0 зарядов мог уйти в underflow при сборе;
   добавлена ранняя проверка `build_gather_points == 0`.
3. `fog_update`: аргументы `FogMap::reveal_area` были перепутаны
   (`local_player_id` и `owner`); из-за этого чужой юнит/здание раскрывали
   туман не тому владельцу. Исправлено для `Unit`, `Building` и
   `RevealScroll`.

**Файлы:** `src/game/game_logic_plugin/action/action_systems/tests/*`,
`src/game/game_logic_plugin/action/action_systems/{mod.rs,gather_entity.rs,fog_update.rs}`,
`notes.md`.

**Тесты:** `cargo test --quiet` - 160 passed, 0 failed
(114 новых тестов `action_systems`, остальные - прежние 46).

## 2026-12-22 - Шаг 5: app/flow для AppState, загрузки и сборки конфигов

**Сделано:**

- Создан слой `src/app/`: `state.rs` (`AppState`), `mod.rs` (`AppPlugin`),
  `flow.rs` (навигация), `startup_flow.rs` (`BuildUiConfig`, сборка `UiConfig`),
  `in_game_flow.rs` (`BuildConfigs`, сборка `CameraConfig`/`RenderConfig`/
  `GameLogicConfig`/`Players`), `game_setup.rs` (`StartLocalGame`, online setup).
- `app_state.rs` удалён, все импорты переведены на `crate::app::AppState`.
- `AppPlugin` инициализирует `AppState` и регистрирует все сообщения
  (`AppMessageExt::register_all_messages`), `GameLogic` больше не делает это сам.
- Добавлены app-level сообщения в `world/events/app_messages.rs`:
  `AppNavigation` (экраны/выход) и `StartLocalGame` (намерение из offline setup).
- UI-кнопки больше не меняют `NextState<AppState>` напрямую: main menu,
  settings close, burger menu пишут `AppNavigation`.
- `offline_game_config` пишет `StartLocalGame`; сборка локальной игры живёт
  в `app/game_setup.rs` (вместо panic при отсутствии расы - лог и выход).
- `ui/first_loading_screen` теперь только `LoadingScreen`; удалены
  `ui/in_game_asset_loading/` и `ui/online_game_config/` (их flow перенесён в
  `app`).
- `in_game_flow`/`startup_flow` зарегистрированы в `AppPlugin`, `main.rs`
  добавляет `AppPlugin` до остальных плагинов.

**Файлы:** `src/app/*`, `src/world/events/{app_messages.rs,mod.rs}`,
`src/main.rs`, `src/ui/mod.rs`, `src/ui/{first_loading_screen,main_menu,settings_menu,offline_game_config,in_game_ui}/*`,
`src/game/game_logic_plugin/mod.rs`.

**Тесты:** `cargo check` (без новых ошибок/предупреждений об импортах) и
`cargo test --quiet` - 46 passed, 0 failed.

**Хвосты:** общие ресурсы `CombatOrders`, `MovementCostGrid`, `BotMemories`
всё ещё вне `world`; `StartLocalGame` обрабатывается в состоянии
`OfflineGameSetupMenu`; онлайн-режим остаётся заглушкой.

## 2026-12-22 - Шаг 4: loading_utils в io и единая проверка загрузки

**Сделано:**

- `utils_debug/loading_utils.rs` перенесён в `io/loading_utils.rs`.
- `load_raw_game_assets` перенесён в `game_assets_loader_plugin.rs` (он
  специфичен для `RawRaceAssets`, а не общий).
- Проверки `all_data_loaded`, `all_values_loaded`, `all_fields_loaded`
  сведены к `handle_is_loaded` + `all_handles_loaded`; первые две остались
  тонкими адаптерами для срезов и HashMap.
- `all_fields_loaded` удалён из `game_assets_loader_plugin.rs`; загрузка
  `RaceAssets` теперь идёт через `all_handles_loaded`.
- `utils_debug` теперь содержит только `debug.rs` и `regenerate_world.rs`.

**Файлы:** `src/io/loading_utils.rs`, `src/io/mod.rs`,
`src/utils_debug/mod.rs`, `src/io/in_game_loading/game_assets_loader_plugin.rs`,
`src/io/startup_loading/{fonts_loader_plugin.rs,localization_loader_plugin.rs,units_data_loader_plugin.rs,buildings_data_loader_plugin.rs}`.

**Тесты:** `cargo test --quiet` - 46 passed, 0 failed.

**Примечание:** раньше `all_fields_loaded` при отсутствии load state
возвращал `true`; теперь единая проверка возвращает `false`.

## 2026-12-22 - Шаг 3: убраны обратные зависимости world

**Сделано:**

- `Language` и `Localization` перенесены в
  `world/ui_and_graphic_resources/localization.rs`, там же тест на fallback.
- `Fonts` перенесён в `world/ui_and_graphic_resources/fonts.rs`.
- `SettingsConfig`, `GraphicsQuality`, `GameSpeed`, `ColorblindMode`
  перенесены в `world/settings.rs`; `io` теперь только загружает/сохраняет
  настройки.
- `CombatCommand` перенесён в `world/combat.rs`.
- `BotTurnPlan` перенесён в `world/ai.rs`.
- Пути ассетов для шрифтов/локализации остались в `io` как локальные функции.
- `src/world` больше не содержит импортов `crate::game`, `crate::io`, `crate::ui`.

**Файлы:** `src/world/{settings.rs,combat.rs,ai.rs}`,
`src/world/ui_and_graphic_resources/{fonts.rs,localization.rs}`,
`src/io/startup_loading/{fonts_loader_plugin.rs,localization_loader_plugin.rs,setting_loader_saver_plugin.rs}`,
`src/game/game_logic_plugin/{ai,combat}/*`, `src/world/{game_configs.rs,turn_manager.rs}`
и импорты в `ui`.

**Тесты:** `cargo test --quiet` - 46 passed, 0 failed.

## 2026-12-22 - Шаг 2: чистые хелперы в world

**Сделано:**

- `tile()` перенесён из `action_systems/mod.rs` в `world/grid.rs`.
- `biome_matches()` перенесён из `build_entity.rs` в `world/rules.rs`.
- Добавлены unit-тесты для `tile` (границы карты) и `biome_matches`
  (размер биома, любой подходящий биом, `ExistingOwnBuilding`).
- UI (`availability.rs`, `selection.rs`, `overhead/menu.rs`) и игровые
  action-systems импортируют хелперы из `world::grid`/`world::rules`.
- Реэкспорт `tile` из `action_systems` удалён, чтобы не возвращать связность.

**Файлы:** `src/world/grid.rs`, `src/world/rules.rs`, `src/world/mod.rs`,
`src/game/game_logic_plugin/action/action_systems/*`,
`src/ui/in_game_ui/right_panel/skills/*`, `src/ui/in_game_ui/overhead/menu.rs`.

**Тесты:** `cargo test --quiet` - 45 passed, 0 failed.

## 2026-12-22 - Шаг 1: перенос events в world

**Сделано:**

- `src/game/events/` перенесён в `src/world/events/`.
- Payload-типы `TileContent`, `JustSelectedTile`, `AlreadySelectedTile`
  перенесены в `world/components.rs`, `TileLayer` остался там же.
- `game/game_logic_plugin/components.rs` удалён.
- Все импорты обновлены на `crate::world::events` и `crate::world::components`.
- `AppMessageExt::register_all_messages` теперь живёт в `world/events`.

**Файлы:** `src/world/events/*`, `src/world/components.rs`,
`src/world/mod.rs`, `src/game/mod.rs`, `src/game/game_logic_plugin/mod.rs`
и импорты в `game`/`ui`/`renderer`.

**Тесты:** `cargo check` и `cargo test --quiet` - 40 passed, 0 failed.

**Хвосты:** `world/events` пока импортирует только `world`, обратных
зависимостей от `game`/`ui`/`io` в нём нет.

## 2026-12-22 - Документация и аудит архитектуры

**Задача:** зафиксировать правила проекта для агентов и провести первичный
обзор архитектуры без изменения кода.

**Сделано:**

- Создан `AGENTS.md`: правила работы, карта модулей, поток данных, жизненный
  цикл `AppState`, чеклист перед завершением задачи.
- Создан `DEVLOG.md` (этот файл).
- Зафиксирован список архитектурного долга в `AGENTS.md` (раздел 8).

**Ключевые наблюдения:**

- `world` уже содержит основную массу игровых данных, но есть обратные
  зависимости: `world -> io` (типы настроек/локализации/шрифтов) и
  `world -> game` (`BotTurnPlan`, `CombatCommand` в `turn_manager`).
- `game/events` нужен UI и рендеру; перенос в `world/events` требует также
  перенести `JustSelectedTile`, `TileContent`, `AlreadySelectedTile`.
- UI импортирует игровые хелперы `tile` и `biome_matches` - их лучше вынести
  в `world`.
- Жизненным циклом и сборкой конфигов владеет `ui`; целевое место - отдельный
  `app`/`flow` слой.
- `utils_debug/loading_utils.rs` относится к `io`, а `world/hex.rs` уже на
  своём месте.

**Тесты:** `cargo test --quiet` - 40 passed, 0 failed (код не менялся,
проверено базовое состояние).

**Следующие шаги (по согласованию):**

1. Перенести `game/events` в `world/events` вместе с payload-типами.
2. Вынести чистые хелперы `tile`, `biome_matches` в `world`.
3. Убрать обратные зависимости `world -> io` и `world -> game`.
4. Выделить `app`/`flow` для переходов состояний и загрузки.
