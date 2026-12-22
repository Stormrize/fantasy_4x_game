use bevy::color::Color;
use bevy::ecs::system::Res;
use bevy::picking::events::PointerClick;
use bevy::prelude::{
    BorderColor, BorderRadius, Bundle, ChildOf, Commands, Component, DespawnOnExit, Entity, Font,
    FontSize, Handle, MessageWriter, On, Query, Text, TextColor, TextFont, UiRect,
};
use bevy::text::FontSource;
use bevy::ui::{AlignItems, BackgroundColor, FlexDirection, JustifyContent, Node, Val};
use bevy::utils::default;
use bevy_persistent::Persistent;

use crate::app::AppState;
use crate::ui::TranslationKey;
use crate::ui::colors::{COLOR_ACCENT_GOLD, COLOR_DANGER_BG, COLOR_PANEL_BG};
use crate::world::events::app_messages::AppNavigation;
use crate::world::game_configs::UiConfig;
use crate::world::settings::SettingsConfig;

#[derive(Component)]
pub(super) enum MainMenuButtons {
    Start,
    Resume,
    Multiplayer,
    Settings,
    Exit,
}

impl MainMenuButtons {
    const ALL_ENUMS: [MainMenuButtons; 5] = [
        Self::Start,
        Self::Resume,
        Self::Multiplayer,
        Self::Settings,
        Self::Exit,
    ];

    const ALL_KEYS: [&str; 5] = [
        "new_game",
        "resume_game",
        "multiplayer",
        "settings_menu",
        "exit_game",
    ];
}

pub(super) fn spawn_main_menu(
    mut commands: Commands,
    ui: Res<UiConfig>,
    settings: Res<Persistent<SettingsConfig>>,
) {
    let font = ui.font(settings.language);
    // делаем панель коричневого цвета на весь экран
    let panel = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceEvenly,
                ..default()
            },
            BackgroundColor(COLOR_PANEL_BG),
            DespawnOnExit(AppState::MainMenu),
        ))
        .id();

    // проходимся по кнопкам
    for (button_type, key) in MainMenuButtons::ALL_ENUMS
        .into_iter()
        .zip(MainMenuButtons::ALL_KEYS)
    {
        // создаем контейнер для кнопок
        let container = commands
            .spawn((spawn_main_button_bundle(button_type), ChildOf(panel)))
            .id();

        // проверяем были ли кнопки нажаты через observers поэтому работает в setup
        check_button_clicked(&mut commands, container);

        // создаем текст в контейнере
        commands.spawn((
            spawn_text_bundle(ui.get(settings.language, key), &font, key),
            ChildOf(container),
        ));
    }
}

//---------------------------------------------------------------------------------------------------------------------------//

fn spawn_main_button_bundle(button_type: MainMenuButtons) -> impl Bundle {
    (
        Node {
            width: Val::Percent(35.0),
            height: Val::Percent(8.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(4.0)),
            ..default()
        },
        BorderColor::all(COLOR_ACCENT_GOLD),
        BackgroundColor(COLOR_DANGER_BG),
        button_type,
    )
}

fn spawn_text_bundle(translated_text: &str, font: &Handle<Font>, key: &'static str) -> impl Bundle {
    (
        Text::new(translated_text),
        TextFont {
            font: FontSource::Handle(font.clone()),
            font_size: FontSize::Px(20.0),
            ..default()
        },
        TextColor(Color::WHITE),
        TranslationKey(key),
    )
}

fn check_button_clicked(commands: &mut Commands, container: Entity) {
    commands.entity(container).observe(
        |trigger: On<PointerClick>,
         mut navigation: MessageWriter<AppNavigation>,
         button_type: Query<&MainMenuButtons>| {
            if let Ok(button_type) = button_type.get(trigger.entity) {
                match button_type {
                    MainMenuButtons::Exit => {
                        navigation.write(AppNavigation::ExitGame);
                    }
                    MainMenuButtons::Multiplayer => {
                        navigation.write(AppNavigation::OpenOnlineSetup);
                    }
                    MainMenuButtons::Settings => {
                        navigation.write(AppNavigation::OpenSettingsMenu);
                    }
                    MainMenuButtons::Start => {
                        navigation.write(AppNavigation::OpenOfflineSetup);
                    }
                    MainMenuButtons::Resume => {
                        // todo not forget to load
                        navigation.write(AppNavigation::ResumeGame);
                    }
                }
            }
        },
    );
}
