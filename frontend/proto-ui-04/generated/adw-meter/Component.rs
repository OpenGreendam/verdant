#[allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    unused_variables,
    unused_mut,
    unused_imports,
    unused_parens,
    dead_code,
    unreachable_code,
    unreachable_patterns
)]
mod __pui_generated {
    use ::gpui as g;
    use ::proto_ui_gpui_support as p;

    type Cx<'a, T> = g::Context<'a, T>;
    type Str = g::SharedString;
    type Sty = g::StyleRefinement;

    #[derive(Clone, Debug)]
    pub struct AdwMeterProps {
        pub shape: String,
        pub left: f64,
        pub right: f64,
        pub average: f64,
        pub accent: bool,
    }

    impl AdwMeterProps {
        pub fn new() -> Self {
            Self {
                shape: String::from("columns"),
                left: 100.0,
                right: 100.0,
                average: 0.0,
                accent: false,
            }
        }
    }

    impl Default for AdwMeterProps {
        fn default() -> Self {
            Self::new()
        }
    }

    #[derive(Clone, Debug)]
    pub struct AdwMeterProjection {
        left: f64,
        right: f64,
        average: f64,
        louder: f64,
    }

    impl AdwMeterProjection {
        pub fn left(&self) -> f64 {
            self.left
        }

        pub fn right(&self) -> f64 {
            self.right
        }

        pub fn average(&self) -> f64 {
            self.average
        }

        pub fn louder(&self) -> f64 {
            self.louder
        }
    }

    pub struct AdwMeter {
        props: AdwMeterProps,
        style_projection: Option<Box<dyn Fn(&AdwMeterProjection, &mut Sty)>>,
        resolve_token: Box<dyn Fn(&str, &mut Sty)>,
    }

    impl AdwMeter {
        pub fn new(props: AdwMeterProps, resolve_token: impl Fn(&str, &mut Sty) + 'static) -> Self {
            Self {
                props,
                style_projection: None,
                resolve_token: Box::new(resolve_token),
            }
        }

        pub fn with_style_projection(
            mut self,
            s: impl Fn(&AdwMeterProjection, &mut Sty) + 'static,
        ) -> Self {
            self.style_projection = Some(Box::new(s));
            self
        }

        pub fn projection(&self) -> AdwMeterProjection {
            AdwMeterProjection {
                left: self.props.left,
                right: self.props.right,
                average: self.props.average,
                louder: Self::__pui_fn_3(self.props.left, self.props.right),
            }
        }

        pub fn set_props(&mut self, props: AdwMeterProps, cx: &mut Cx<Self>) {
            let changed = self.props.shape != props.shape
                || p::diff_f64(self.props.left, props.left)
                || p::diff_f64(self.props.right, props.right)
                || p::diff_f64(self.props.average, props.average)
                || self.props.accent != props.accent;
            self.props = props;
            if changed {
                cx.notify();
            }
        }

        fn __pui_fn_3(p1: f64, p2: f64) -> f64 {
            if p1 < p2 {
                100.0 - p1
            } else {
                100.0 - p2
            }
        }

        fn __pui_fn_12(p0: &str) -> g::ArcCow<'static, [Str]> {
            if p0 == "columns" {
                {
                    static T: &[Str] = &[
                        Str::new_static("relative"),
                        Str::new_static("w-meter"),
                        Str::new_static("h-full"),
                    ];
                    g::ArcCow::Borrowed(T)
                }
            } else {
                {
                    static T: &[Str] = &[Str::new_static("hidden")];
                    g::ArcCow::Borrowed(T)
                }
            }
        }

        fn __pui_fn_13(arg_0: f64) -> g::ArcCow<'static, [Str]> {
            if arg_0 <= 0.02 {
                {
                    static T: &[Str] = &[
                        Str::new_static("absolute"),
                        Str::new_static("meter-lamp"),
                        Str::new_static("bg-error"),
                    ];
                    g::ArcCow::Borrowed(T)
                }
            } else {
                {
                    static T: &[Str] = &[
                        Str::new_static("absolute"),
                        Str::new_static("meter-lamp"),
                        Str::new_static("bg-plot"),
                    ];
                    g::ArcCow::Borrowed(T)
                }
            }
        }

        fn __pui_fn_16(arg_0: f64) -> g::ArcCow<'static, [Str]> {
            if arg_0 <= 0.02 {
                return {
                    static T: &[Str] = &[
                        Str::new_static("absolute"),
                        Str::new_static("meter-fill-y"),
                        Str::new_static("scale-top-[var(--pui-left)]"),
                        Str::new_static("bg-error"),
                    ];
                    g::ArcCow::Borrowed(T)
                };
            }
            if arg_0 < 5.02 {
                return {
                    static T: &[Str] = &[
                        Str::new_static("absolute"),
                        Str::new_static("meter-fill-y"),
                        Str::new_static("scale-top-[var(--pui-left)]"),
                        Str::new_static("bg-meter-high"),
                    ];
                    g::ArcCow::Borrowed(T)
                };
            }
            {
                static T: &[Str] = &[
                    Str::new_static("absolute"),
                    Str::new_static("meter-fill-y"),
                    Str::new_static("scale-top-[var(--pui-left)]"),
                    Str::new_static("bg-meter-low"),
                ];
                g::ArcCow::Borrowed(T)
            }
        }

        fn __pui_fn_18(arg_0: f64) -> g::ArcCow<'static, [Str]> {
            if arg_0 <= 0.02 {
                return {
                    static T: &[Str] = &[
                        Str::new_static("absolute"),
                        Str::new_static("meter-fill-y"),
                        Str::new_static("scale-top-[var(--pui-right)]"),
                        Str::new_static("bg-error"),
                    ];
                    g::ArcCow::Borrowed(T)
                };
            }
            if arg_0 < 5.02 {
                return {
                    static T: &[Str] = &[
                        Str::new_static("absolute"),
                        Str::new_static("meter-fill-y"),
                        Str::new_static("scale-top-[var(--pui-right)]"),
                        Str::new_static("bg-meter-high"),
                    ];
                    g::ArcCow::Borrowed(T)
                };
            }
            {
                static T: &[Str] = &[
                    Str::new_static("absolute"),
                    Str::new_static("meter-fill-y"),
                    Str::new_static("scale-top-[var(--pui-right)]"),
                    Str::new_static("bg-meter-low"),
                ];
                g::ArcCow::Borrowed(T)
            }
        }
    }

    impl g::Render for AdwMeter {
        fn render(&mut self, _window: &mut g::Window, cx: &mut Cx<Self>) -> impl g::IntoElement {
            use g::InteractiveElement as _;
            use g::IntoElement as _;
            use g::ParentElement as _;
            use g::StatefulInteractiveElement as _;
            use g::Styled as _;
            let mut node = g::div();
            p::style_tokens_vars(
                &["relative", "size-full"],
                &[
                    (
                        "--pui-louder",
                        p::format_number(Self::__pui_fn_3(self.props.left, self.props.right)),
                    ),
                    ("--pui-average", p::format_number(self.props.average)),
                    ("--pui-left", p::format_number(self.props.left)),
                    ("--pui-right", p::format_number(self.props.right)),
                ],
                Some(self.resolve_token.as_ref()),
                node.style(),
            );
            if self.props.shape.as_str() != "columns" {
                p::style_tokens_vars(
                    &["bg-control"],
                    &[
                        (
                            "--pui-louder",
                            p::format_number(Self::__pui_fn_3(self.props.left, self.props.right)),
                        ),
                        ("--pui-average", p::format_number(self.props.average)),
                        ("--pui-left", p::format_number(self.props.left)),
                        ("--pui-right", p::format_number(self.props.right)),
                    ],
                    Some(self.resolve_token.as_ref()),
                    node.style(),
                );
            }
            if self.props.shape.as_str() == "columns" {
                p::style_tokens_vars(
                    &["flex", "justify-center", "gap-meter"],
                    &[
                        (
                            "--pui-louder",
                            p::format_number(Self::__pui_fn_3(self.props.left, self.props.right)),
                        ),
                        ("--pui-average", p::format_number(self.props.average)),
                        ("--pui-left", p::format_number(self.props.left)),
                        ("--pui-right", p::format_number(self.props.right)),
                    ],
                    Some(self.resolve_token.as_ref()),
                    node.style(),
                );
            }
            if let Some(a) = &self.style_projection {
                a(&self.projection(), node.style());
            }
            node = node.child({
                let mut node = g::div();
                let tokens = if self.props.shape.as_str() == "line" {
                    {
                        static T: &[Str] = &[
                            Str::new_static("absolute"),
                            Str::new_static("meter-fill-x"),
                            Str::new_static("scale-right-[var(--pui-louder)]"),
                            Str::new_static("bg-meter-low"),
                        ];
                        g::ArcCow::Borrowed(T)
                    }
                } else {
                    if self.props.shape.as_str() == "columns" {
                        {
                            static T: &[Str] = &[Str::new_static("hidden")];
                            g::ArcCow::Borrowed(T)
                        }
                    } else {
                        if self.props.accent {
                            {
                                static T: &[Str] = &[
                                    Str::new_static("absolute"),
                                    Str::new_static("meter-fill-x"),
                                    Str::new_static("scale-right-[var(--pui-average)]"),
                                    Str::new_static("bg-accent"),
                                    Str::new_static("opacity-50"),
                                ];
                                g::ArcCow::Borrowed(T)
                            }
                        } else {
                            {
                                static T: &[Str] = &[
                                    Str::new_static("absolute"),
                                    Str::new_static("meter-fill-x"),
                                    Str::new_static("scale-right-[var(--pui-average)]"),
                                    Str::new_static("bg-secondary"),
                                    Str::new_static("opacity-50"),
                                ];
                                g::ArcCow::Borrowed(T)
                            }
                        }
                    }
                };
                for t in tokens.iter() {
                    p::style_token_vars(
                        t.as_str(),
                        &[
                            (
                                "--pui-louder",
                                p::format_number(Self::__pui_fn_3(
                                    self.props.left,
                                    self.props.right,
                                )),
                            ),
                            ("--pui-average", p::format_number(self.props.average)),
                            ("--pui-left", p::format_number(self.props.left)),
                            ("--pui-right", p::format_number(self.props.right)),
                        ],
                        Some(self.resolve_token.as_ref()),
                        node.style(),
                    );
                }
                node
            });
            node = node.child({
                let mut node = g::div();
                let tokens = if self.props.shape.as_str() != "reading"
                    || Self::__pui_fn_3(self.props.left, self.props.right) <= 0.0
                {
                    {
                        static T: &[Str] = &[Str::new_static("hidden")];
                        g::ArcCow::Borrowed(T)
                    }
                } else {
                    if self.props.left <= 0.02 {
                        {
                            static T: &[Str] = &[
                                Str::new_static("absolute"),
                                Str::new_static("meter-mark"),
                                Str::new_static("scale-left-[var(--pui-louder)]"),
                                Str::new_static("bg-error"),
                            ];
                            g::ArcCow::Borrowed(T)
                        }
                    } else {
                        if self.props.accent {
                            {
                                static T: &[Str] = &[
                                    Str::new_static("absolute"),
                                    Str::new_static("meter-mark"),
                                    Str::new_static("scale-left-[var(--pui-louder)]"),
                                    Str::new_static("bg-accent"),
                                ];
                                g::ArcCow::Borrowed(T)
                            }
                        } else {
                            {
                                static T: &[Str] = &[
                                    Str::new_static("absolute"),
                                    Str::new_static("meter-mark"),
                                    Str::new_static("scale-left-[var(--pui-louder)]"),
                                    Str::new_static("bg-secondary"),
                                ];
                                g::ArcCow::Borrowed(T)
                            }
                        }
                    }
                };
                for t in tokens.iter() {
                    p::style_token_vars(
                        t.as_str(),
                        &[
                            (
                                "--pui-louder",
                                p::format_number(Self::__pui_fn_3(
                                    self.props.left,
                                    self.props.right,
                                )),
                            ),
                            ("--pui-average", p::format_number(self.props.average)),
                            ("--pui-left", p::format_number(self.props.left)),
                            ("--pui-right", p::format_number(self.props.right)),
                        ],
                        Some(self.resolve_token.as_ref()),
                        node.style(),
                    );
                }
                node
            });
            node = node.child({
                let mut node = g::div();
                let tokens = Self::__pui_fn_12(self.props.shape.as_str());
                for t in tokens.iter() {
                    p::style_token_vars(
                        t.as_str(),
                        &[
                            (
                                "--pui-louder",
                                p::format_number(Self::__pui_fn_3(
                                    self.props.left,
                                    self.props.right,
                                )),
                            ),
                            ("--pui-average", p::format_number(self.props.average)),
                            ("--pui-left", p::format_number(self.props.left)),
                            ("--pui-right", p::format_number(self.props.right)),
                        ],
                        Some(self.resolve_token.as_ref()),
                        node.style(),
                    );
                }
                node = node.child({
                    let mut node = g::div();
                    let tokens = Self::__pui_fn_13(self.props.left);
                    for t in tokens.iter() {
                        p::style_token_vars(
                            t.as_str(),
                            &[
                                (
                                    "--pui-louder",
                                    p::format_number(Self::__pui_fn_3(
                                        self.props.left,
                                        self.props.right,
                                    )),
                                ),
                                ("--pui-average", p::format_number(self.props.average)),
                                ("--pui-left", p::format_number(self.props.left)),
                                ("--pui-right", p::format_number(self.props.right)),
                            ],
                            Some(self.resolve_token.as_ref()),
                            node.style(),
                        );
                    }
                    node
                });
                node = node.child({
                    let mut node = g::div();
                    p::style_tokens_vars(
                        &["absolute", "meter-way", "bg-plot"],
                        &[
                            (
                                "--pui-louder",
                                p::format_number(Self::__pui_fn_3(
                                    self.props.left,
                                    self.props.right,
                                )),
                            ),
                            ("--pui-average", p::format_number(self.props.average)),
                            ("--pui-left", p::format_number(self.props.left)),
                            ("--pui-right", p::format_number(self.props.right)),
                        ],
                        Some(self.resolve_token.as_ref()),
                        node.style(),
                    );
                    node = node.child({
                        let mut node = g::div();
                        let tokens = Self::__pui_fn_16(self.props.left);
                        for t in tokens.iter() {
                            p::style_token_vars(
                                t.as_str(),
                                &[
                                    (
                                        "--pui-louder",
                                        p::format_number(Self::__pui_fn_3(
                                            self.props.left,
                                            self.props.right,
                                        )),
                                    ),
                                    ("--pui-average", p::format_number(self.props.average)),
                                    ("--pui-left", p::format_number(self.props.left)),
                                    ("--pui-right", p::format_number(self.props.right)),
                                ],
                                Some(self.resolve_token.as_ref()),
                                node.style(),
                            );
                        }
                        node
                    });
                    node
                });
                node
            });
            node = node.child({
                let mut node = g::div();
                let tokens = Self::__pui_fn_12(self.props.shape.as_str());
                for t in tokens.iter() {
                    p::style_token_vars(
                        t.as_str(),
                        &[
                            (
                                "--pui-louder",
                                p::format_number(Self::__pui_fn_3(
                                    self.props.left,
                                    self.props.right,
                                )),
                            ),
                            ("--pui-average", p::format_number(self.props.average)),
                            ("--pui-left", p::format_number(self.props.left)),
                            ("--pui-right", p::format_number(self.props.right)),
                        ],
                        Some(self.resolve_token.as_ref()),
                        node.style(),
                    );
                }
                node = node.child({
                    let mut node = g::div();
                    let tokens = Self::__pui_fn_13(self.props.right);
                    for t in tokens.iter() {
                        p::style_token_vars(
                            t.as_str(),
                            &[
                                (
                                    "--pui-louder",
                                    p::format_number(Self::__pui_fn_3(
                                        self.props.left,
                                        self.props.right,
                                    )),
                                ),
                                ("--pui-average", p::format_number(self.props.average)),
                                ("--pui-left", p::format_number(self.props.left)),
                                ("--pui-right", p::format_number(self.props.right)),
                            ],
                            Some(self.resolve_token.as_ref()),
                            node.style(),
                        );
                    }
                    node
                });
                node = node.child({
                    let mut node = g::div();
                    p::style_tokens_vars(
                        &["absolute", "meter-way", "bg-plot"],
                        &[
                            (
                                "--pui-louder",
                                p::format_number(Self::__pui_fn_3(
                                    self.props.left,
                                    self.props.right,
                                )),
                            ),
                            ("--pui-average", p::format_number(self.props.average)),
                            ("--pui-left", p::format_number(self.props.left)),
                            ("--pui-right", p::format_number(self.props.right)),
                        ],
                        Some(self.resolve_token.as_ref()),
                        node.style(),
                    );
                    node = node.child({
                        let mut node = g::div();
                        let tokens = Self::__pui_fn_18(self.props.right);
                        for t in tokens.iter() {
                            p::style_token_vars(
                                t.as_str(),
                                &[
                                    (
                                        "--pui-louder",
                                        p::format_number(Self::__pui_fn_3(
                                            self.props.left,
                                            self.props.right,
                                        )),
                                    ),
                                    ("--pui-average", p::format_number(self.props.average)),
                                    ("--pui-left", p::format_number(self.props.left)),
                                    ("--pui-right", p::format_number(self.props.right)),
                                ],
                                Some(self.resolve_token.as_ref()),
                                node.style(),
                            );
                        }
                        node
                    });
                    node
                });
                node
            });
            node
        }
    }
}

pub use self::__pui_generated::*;
