use iced::widget::{button, column, container, mouse_area, row, text, Space};
use iced::{window, Alignment, Element, Length, Point, Task, Theme};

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
                traffic_light_offset: Some(Point::new(14.0, 44.0)),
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

    fn view(&self, _window_id: window::Id) -> Element<Message> {
        let title_bar = title_bar(
            "My App",
            14.0, // Should match x offset in window settings
            row![
                menu_button("File"),
                menu_button("Edit"),
                menu_button("View"),
                menu_button("Window"),
                menu_button("Help"),
            ]
            .spacing(5),
            Message::StartDrag,
        );

        let content = container(
            text("The traffic lights should be offset by (14, 10)")
                .size(20),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill);

        column![title_bar, content].into()
    }
}

fn menu_button(label: &'static str) -> Element<Message> {
    button(text(label).size(13))
        .on_press(Message::MenuAction(label))
        .padding([4, 8])
        .style(button::text)
        .into()
}

fn title_bar<'a, Message>(
    title: &'a str,
    offset_x: f32,
    controls: impl Into<Element<'a, Message>>,
    on_drag: Message,
) -> Element<'a, Message>
where
    Message: 'a + Clone,
{
    let traffic_lights_spacer =
        Space::new().width(Length::Fixed(offset_x + 70.0)); // Approximate width of traffic lights

    let content = row![
        traffic_lights_spacer,
        controls.into(),
        container(text(title).size(13).style(text::secondary))
            .width(Length::Fill)
            .center_x(Length::Fill), // Center title in remaining space
        // Add some right padding or controls if needed
        Space::new().width(Length::Fixed(offset_x + 70.0)), // Balance for centering
    ]
    .align_y(Alignment::Center)
    .padding([0, 10])
    .spacing(10)
    .height(Length::Fixed(60.0));

    let background = container(content).style(|theme: &Theme| {
        let palette = theme.extended_palette();
        container::Style::default().background(palette.background.weak.color)
    });

    mouse_area(background)
        .on_press(on_drag)
        .into()
}
