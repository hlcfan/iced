//! A title bar widget.
use crate::core::alignment;
use crate::core::renderer;
use crate::core::{Element, Length, Padding, Pixels};
use crate::{container, text};
use crate::{Container, MouseArea, Row, Space};

/// A title bar.
pub struct TitleBar<'a, Message, Theme = crate::Theme, Renderer = crate::Renderer>
where
    Theme: container::Catalog + text::Catalog,
    Renderer: renderer::Renderer,
{
    controls: Option<Element<'a, Message, Theme, Renderer>>,
    traffic_light_offset_x: Option<f32>,
    on_drag: Option<Message>,
    height: Length,
    padding: Padding,
    spacing: Pixels,
    style: ContainerStyle<'a, Theme>,
}

type ContainerStyle<'a, Theme> = Option<Box<dyn Fn(&Theme) -> container::Style + 'a>>;

impl<'a, Message, Theme, Renderer> TitleBar<'a, Message, Theme, Renderer>
where
    Theme: container::Catalog + text::Catalog + 'a,
    Renderer: renderer::Renderer,
{
    /// Creates a new [`TitleBar`].
    pub fn new() -> Self {
        Self {
            controls: None,
            traffic_light_offset_x: None,
            on_drag: None,
            height: Length::Fixed(60.0),
            padding: Padding::from([0.0, 10.0]),
            spacing: Pixels(10.0),
            style: None,
        }
    }

    /// Sets the controls of the [`TitleBar`].
    pub fn controls(mut self, controls: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        self.controls = Some(controls.into());
        self
    }

    /// Sets the traffic light offset x of the [`TitleBar`].
    pub fn traffic_light_offset_x(mut self, offset: impl Into<f32>) -> Self {
        self.traffic_light_offset_x = Some(offset.into());
        self
    }

    /// Sets the message to produce when the [`TitleBar`] is dragged.
    pub fn on_drag(mut self, message: Message) -> Self {
        self.on_drag = Some(message);
        self
    }

    /// Sets the height of the [`TitleBar`].
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// Sets the padding of the [`TitleBar`].
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Sets the spacing of the [`TitleBar`].
    pub fn spacing(mut self, spacing: impl Into<Pixels>) -> Self {
        self.spacing = spacing.into();
        self
    }

    /// Sets the style of the [`TitleBar`].
    pub fn style(mut self, style: impl Fn(&Theme) -> container::Style + 'a) -> Self {
        self.style = Some(Box::new(style));
        self
    }
}

impl<'a, Message, Theme, Renderer> From<TitleBar<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Theme: container::Catalog + text::Catalog + 'a,
    Renderer: renderer::Renderer + 'a + crate::core::text::Renderer,
    <Theme as container::Catalog>::Class<'a>: From<container::StyleFn<'a, Theme>>,
{
    fn from(title_bar: TitleBar<'a, Message, Theme, Renderer>) -> Self {
        let offset_x = title_bar.traffic_light_offset_x.unwrap_or(0.0);

        let traffic_lights_spacer =
            Space::new().width(Length::Fixed(offset_x + 70.0));

        let mut row = Row::new().push(traffic_lights_spacer);

        if let Some(controls) = title_bar.controls {
            row = row.push(controls);
        }

        row = row.push(Space::new().width(Length::Fill));

        let content = row
            .align_y(alignment::Vertical::Center)
            .padding(title_bar.padding)
            .spacing(title_bar.spacing)
            .height(title_bar.height);

        let mut background = Container::new(content);

        if let Some(style) = title_bar.style {
            background = background.style(style);
        }

        if let Some(on_drag) = title_bar.on_drag {
            MouseArea::new(background).on_press(on_drag).into()
        } else {
            background.into()
        }
    }
}
