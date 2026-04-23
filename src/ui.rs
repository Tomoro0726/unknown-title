use bevy::prelude::*;

pub fn setup_ui(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn(Camera2d);

    let font_handle = asset_server.load("fonts/NewTegomin-Regular.ttf");
    let text_style = TextFont {
        font: font_handle,
        font_size: 20.0,
        ..default()
    };
    let text_color = TextColor(Color::WHITE);
    let border_rect = UiRect::all(Val::Px(1.0));
    let border_color = BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.5));

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::FlexStart,
                border: border_rect,
                ..default()
            },
            border_color,
        ))
        .with_children(|parent| {
            parent
                .spawn((
                    Node {
                        width: Val::Percent(25.0),
                        height: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::FlexStart,
                        border: border_rect,
                        ..default()
                    },
                    border_color,
                ))
                .with_children(|parent| {
                    parent
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Percent(33.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: border_rect,
                                ..default()
                            },
                            border_color,
                        ))
                        .with_children(|parent| {
                            parent.spawn((Text::new("顔"), text_style.clone(), text_color));
                        });

                    parent
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                flex_grow: 1.0,
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: border_rect,
                                ..default()
                            },
                            border_color,
                        ))
                        .with_children(|parent| {
                            parent.spawn((Text::new("会話ログ"), text_style.clone(), text_color));
                        });

                    parent
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Px(50.0),
                                flex_direction: FlexDirection::Row,
                                justify_content: JustifyContent::FlexStart,
                                border: border_rect,
                                ..default()
                            },
                            border_color,
                        ))
                        .with_children(|parent| {
                            parent
                                .spawn((
                                    Node {
                                        width: Val::Percent(50.0),
                                        height: Val::Percent(100.0),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        border: border_rect,
                                        ..default()
                                    },
                                    border_color,
                                ))
                                .with_children(|parent| {
                                    parent.spawn((
                                        Text::new("問答"),
                                        text_style.clone(),
                                        text_color,
                                    ));
                                });

                            parent
                                .spawn((
                                    Node {
                                        width: Val::Percent(50.0),
                                        height: Val::Percent(100.0),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        border: border_rect,
                                        ..default()
                                    },
                                    border_color,
                                ))
                                .with_children(|parent| {
                                    parent.spawn((
                                        Text::new("承諾"),
                                        text_style.clone(),
                                        text_color,
                                    ));
                                });
                        });
                });

            parent
                .spawn((
                    Node {
                        flex_grow: 1.0,
                        height: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::FlexStart,
                        border: border_rect,
                        ..default()
                    },
                    border_color,
                ))
                .with_children(|parent| {
                    parent
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Percent(33.0),
                                padding: UiRect::all(Val::Px(10.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: border_rect,
                                ..default()
                            },
                            border_color,
                        ))
                        .with_children(|parent| {
                            parent.spawn((
                                Text::new("棚\n百科事典や前年の報告書を入れたり\nカスタマイズ可"),
                                text_style.clone(),
                                text_color,
                            ));
                        });

                    parent
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                flex_grow: 1.0,
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: border_rect,
                                ..default()
                            },
                            border_color,
                        ))
                        .with_children(|parent| {
                            parent.spawn((Text::new("作業スペース"), text_style, text_color));
                        });
                });
        });
}
