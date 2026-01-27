use iced::widget::{button, column, container, row, text, title_bar};
use iced::{window, Element, Length, Point, Task, Theme};

const TITLE_BAR_HEIGHT: f32 = 80.0;
const TRAFFIC_LIGHT_OFFSET_X: f32 = 14.0;
const TRAFFIC_LIGHT_BUTTON_HEIGHT: f32 = 16.0;

pub fn main() -> iced::Result {
    iced::daemon(App::new, App::update, App::view)
        .title(App::title)
        .run()
}

struct App {
    window_id: window::Id,
}

#[derive(Debug, Clone)]
enum Message {
    StartDrag,
    MenuAction(&'static str),
}

impl App {
    fn new() -> (Self, Task<Message>) {
        let (id, open) = window::open(window::Settings {
            platform_specific: window::settings::PlatformSpecific {
                traffic_light_offset: Some(Point::new(
                    TRAFFIC_LIGHT_OFFSET_X,
                    TITLE_BAR_HEIGHT - TRAFFIC_LIGHT_BUTTON_HEIGHT,
                )),
                title_hidden: true,
                titlebar_transparent: true,
                fullsize_content_view: true,
            },
            ..Default::default()
        });

        (
            Self { window_id: id },
            open.map(|_| Message::StartDrag),
        )
    }

    fn title(&self, _window_id: window::Id) -> String {
        "Traffic Lights Offset".to_string()
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::StartDrag => window::drag(self.window_id),
            Message::MenuAction(action) => {
                println!("Menu action: {action}");
                Task::none()
            }
        }
    }

    fn view(&self, _window_id: window::Id) -> Element<'_, Message> {
        let title_bar = title_bar()
            .height(TITLE_BAR_HEIGHT)
            .traffic_light_offset_x(TRAFFIC_LIGHT_OFFSET_X)
            .controls(
                row![
                    text("🚀").size(20),
                    menu_button("File"),
                    menu_button("Edit"),
                    menu_button("View"),
                    menu_button("Window"),
                    menu_button("Help"),
                ]
                .spacing(5),
            )
            .on_drag(Message::StartDrag)
            .style(|theme: &Theme| {
                let palette = theme.extended_palette();
                container::Style::default().background(palette.background.weak.color)
            });

        let content = container(text(format!(
            "The traffic lights should be offset by ({}, {})",
            TRAFFIC_LIGHT_OFFSET_X,
            TITLE_BAR_HEIGHT - TRAFFIC_LIGHT_BUTTON_HEIGHT
        ))
        .size(20))
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill);

        column![title_bar, content].into()
    }
}

fn menu_button(label: &'static str) -> Element<'static, Message> {
    button(text(label).size(13))
        .on_press(Message::MenuAction(label))
        .padding([4, 8])
        .style(button::text)
        .into()
}

