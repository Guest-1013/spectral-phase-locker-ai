use crate::curve::CurvePoint;
use crate::messages::Message;
use crate::consts::{
    CANVAS_TITLE_SIZE, AXIS_LABEL_SIZE,
    CANVAS_MARGIN, CANVAS_HIT_RADIUS, CANVAS_MIN_POINT_GAP,
    CANVAS_HANDLE_RADIUS, CANVAS_CURVE_WIDTH, CANVAS_GRID_WIDTH,
    CANVAS_NYQUIST_OFFSET,
    CANVAS_BG, CANVAS_GRID, CANVAS_CENTER_LINE,
    CANVAS_CURVE, CANVAS_HANDLE, CANVAS_LABEL, CANVAS_AXIS_LABEL,
};
use nice_plug_iced::iced;
use nice_plug_iced::iced::{
    widget::canvas::{Path, Frame, Stroke, Text, Event, Program, Geometry},
    widget::Action as CanvasAction,
    mouse,
    {Point, Rectangle},
};

// ---------------------------------------------------------------------------
// Canvas curve editor
// ---------------------------------------------------------------------------

pub(crate) struct CurveCanvas {
    pub(crate) points: Vec<CurvePoint>,
    pub(crate) y_min: f32,
    pub(crate) y_max: f32,
    pub(crate) label: &'static str,
    pub(crate) on_changed: fn(Vec<CurvePoint>) -> Message,
}

#[derive(Default)]
pub(crate) struct CurveInteraction {
    pub(crate) dragging: Option<usize>,
}

impl Program<Message> for CurveCanvas {
    type State = CurveInteraction;

    fn update(
        &self,
        state: &mut Self::State,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<CanvasAction<Message>> {
        let margin: f32 = CANVAS_MARGIN;
        let inner_w = (bounds.width - 2.0 * margin).max(0.0);
        let inner_h = (bounds.height - 2.0 * margin).max(0.0);

        // Helper: map normalized data y → pixel y within margin
        let data_to_py = |data_y: f32| -> f32 {
            let t = (data_y - self.y_min) / (self.y_max - self.y_min);
            margin + (1.0 - t) * inner_h
        };

        match event {
            // Left release: finish drag — must handle even when cursor is outside bounds
            Event::Mouse(mouse::Event::ButtonReleased(
                mouse::Button::Left,
            )) => {
                if state.dragging.is_some() {
                    state.dragging = None;
                    return Some(
                        CanvasAction::publish(
                            (self.on_changed)(self.points.clone()),
                        )
                        .and_capture(),
                    );
                }
                None
            }

            // Left click: hit-test → drag, or add point on empty
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let Some(cursor_pos) = cursor.position_in(bounds) else {
                    return None;
                };

                let hit_radius = CANVAS_HIT_RADIUS;
                let mut nearest_idx = None;
                let mut nearest_dist = hit_radius * hit_radius;

                for (i, pt) in self.points.iter().enumerate() {
                    let px = margin + pt.x * inner_w;
                    let py = data_to_py(pt.y);
                    let dx = cursor_pos.x - px;
                    let dy = cursor_pos.y - py;
                    let dist2 = dx * dx + dy * dy;
                    if dist2 < nearest_dist {
                        nearest_dist = dist2;
                        nearest_idx = Some(i);
                    }
                }

                if let Some(idx) = nearest_idx {
                    // Hit a point — start dragging
                    state.dragging = Some(idx);
                    return Some(CanvasAction::capture());
                }

                // Empty space — add a new point
                let nx = ((cursor_pos.x - margin) / inner_w).clamp(0.0, 1.0);
                let ny = self.y_min
                    + (1.0 - (cursor_pos.y - margin) / inner_h) * (self.y_max - self.y_min);
                let ny = ny.clamp(self.y_min, self.y_max);

                let mut new_points = self.points.clone();
                new_points.push(CurvePoint { x: nx, y: ny });
                new_points.sort_by(|a, b| {
                    a.x.partial_cmp(&b.x)
                        .unwrap_or(std::cmp::Ordering::Equal)
                });

                Some(CanvasAction::publish((self.on_changed)(new_points))
                    .and_capture())
            }

            // Cursor moved: drag point — outer anchors vertical only
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                let Some(cursor_pos) = cursor.position_in(bounds) else {
                    return None;
                };

                if let Some(idx) = state.dragging {
                    let nx = ((cursor_pos.x - margin) / inner_w).clamp(0.0, 1.0);
                    let ny = self.y_min
                        + (1.0 - (cursor_pos.y - margin) / inner_h)
                            * (self.y_max - self.y_min);
                    let ny = ny.clamp(self.y_min, self.y_max);

                    let mut new_points = self.points.clone();
                    new_points[idx].y = ny;

                    // Inner points move freely x and y (clamped between neighbors);
                    // outer anchors (idx 0, idx last) keep x fixed
                    if idx > 0 && idx < new_points.len() - 1 {
                        let x = nx.clamp(
                            new_points[idx - 1].x + CANVAS_MIN_POINT_GAP,
                            new_points[idx + 1].x - CANVAS_MIN_POINT_GAP,
                        );
                        new_points[idx].x = x;
                    }

                    return Some(
                        CanvasAction::publish((self.on_changed)(new_points))
                            .and_capture(),
                    );
                }
                None
            }

            // Right click: remove point if hit and more than 2 exist
            Event::Mouse(mouse::Event::ButtonPressed(
                mouse::Button::Right,
            )) => {
                let Some(cursor_pos) = cursor.position_in(bounds) else {
                    return None;
                };

                let hit_radius = CANVAS_HIT_RADIUS;
                let mut nearest_idx = None;
                let mut nearest_dist = hit_radius * hit_radius;

                for (i, pt) in self.points.iter().enumerate() {
                    let px = margin + pt.x * inner_w;
                    let py = data_to_py(pt.y);
                    let dx = cursor_pos.x - px;
                    let dy = cursor_pos.y - py;
                    let dist2 = dx * dx + dy * dy;
                    if dist2 < nearest_dist {
                        nearest_dist = dist2;
                        nearest_idx = Some(i);
                    }
                }

                if let Some(i) = nearest_idx {
                    if self.points.len() <= 2 || i == 0 || i == self.points.len() - 1 {
                        return Some(CanvasAction::capture());
                    }
                    let mut new_points = self.points.clone();
                    new_points.remove(i);
                    return Some(
                        CanvasAction::publish((self.on_changed)(new_points))
                            .and_capture(),
                    );
                }

                // Right-click on empty — no action, just consume event
                Some(CanvasAction::capture())
            }

            _ => None,
        }
    }

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());

        // Background
        frame.fill_rectangle(
            Point::ORIGIN,
            bounds.size(),
            CANVAS_BG,
        );

        // Drawing margin — keeps grid, curve, and handles inside the visible area
        let margin: f32 = CANVAS_MARGIN;
        let inner_w = (bounds.width - 2.0 * margin).max(0.0);
        let inner_h = (bounds.height - 2.0 * margin).max(0.0);

        // Helpers: map data coordinates → pixel coordinates within the margin-reserved area
        let data_to_px = |data_x: f32| -> f32 { margin + data_x * inner_w };
        let data_to_py = |data_y: f32| -> f32 {
            let t = (data_y - self.y_min) / (self.y_max - self.y_min);
            margin + (1.0 - t) * inner_h
        };

        // Grid
        let grid_color = CANVAS_GRID;
        for i in 0..=4 {
            let x = margin + inner_w * i as f32 / 4.0;
            let y = margin + inner_h * i as f32 / 4.0;
            frame.stroke(
                &Path::new(|b| {
                    b.move_to(Point::new(x, margin));
                    b.line_to(Point::new(x, margin + inner_h));
                }),
                Stroke::default().with_color(grid_color).with_width(CANVAS_GRID_WIDTH),
            );
            frame.stroke(
                &Path::new(|b| {
                    b.move_to(Point::new(margin, y));
                    b.line_to(Point::new(margin + inner_w, y));
                }),
                Stroke::default().with_color(grid_color).with_width(CANVAS_GRID_WIDTH),
            );
        }

        // Center line
        let center_line_y = if (self.y_max - self.y_min).abs() > 1e-6 {
            data_to_py(self.y_min + (self.y_max - self.y_min) * 0.5)
        } else {
            margin + inner_h * 0.5
        };
        frame.stroke(
            &Path::new(|b| {
                b.move_to(Point::new(margin, center_line_y));
                b.line_to(Point::new(margin + inner_w, center_line_y));
            }),
            Stroke::default()
                .with_color(CANVAS_CENTER_LINE)
                .with_width(CANVAS_GRID_WIDTH),
        );

        // Curve segments
        let curve_color = CANVAS_CURVE;
        if !self.points.is_empty() {
            let path = {
                let points = &self.points;
                Path::new(move |b| {
                    let first = &points[0];
                    let sx = data_to_px(first.x);
                    let sy = data_to_py(first.y);
                    b.move_to(Point::new(sx, sy));
                    for pt in &points[1..] {
                        let px = data_to_px(pt.x);
                        let py = data_to_py(pt.y);
                        b.line_to(Point::new(px, py));
                    }
                })
            };

            frame.stroke(
                &path,
                Stroke::default()
                    .with_color(curve_color)
                    .with_width(CANVAS_CURVE_WIDTH),
            );
        }

        // Point handles
        let handle_color = CANVAS_HANDLE;
        for pt in &self.points {
            let px = data_to_px(pt.x);
            let py = data_to_py(pt.y);
            frame.fill(&Path::circle(Point::new(px, py), CANVAS_HANDLE_RADIUS), handle_color);
        }

        // Label
        frame.fill_text(Text {
            content: self.label.to_string(),
            position: Point::new(8.0, 0.0),
            color: CANVAS_LABEL,
            size: CANVAS_TITLE_SIZE.into(),
            ..Text::default()
        });

        // X-axis labels
        frame.fill_text(Text {
            content: "0 Hz".to_string(),
            position: Point::new(margin, margin + inner_h + 2.0),
            color: CANVAS_AXIS_LABEL,
            size: AXIS_LABEL_SIZE.into(),
            ..Text::default()
        });
        frame.fill_text(Text {
            content: "Nyquist".to_string(),
            position: Point::new(margin + inner_w - CANVAS_NYQUIST_OFFSET, margin + inner_h + 2.0),
            color: CANVAS_AXIS_LABEL,
            size: AXIS_LABEL_SIZE.into(),
            ..Text::default()
        });

        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        _state: &Self::State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if cursor.is_over(bounds) {
            mouse::Interaction::Crosshair
        } else {
            mouse::Interaction::default()
        }
    }
}
