use std::rc::Rc;

use yew::{prelude::*, virtual_dom::VTag};

const SLOT: &str = "onIcon";

/// Props for [`MatOnIconButtonToggle`]
#[derive(Properties, PartialEq, Clone)]
pub struct OnIconButtonToggleProps {
    pub children: Children,
}

/// Defines header for [`MatIconButtonToggle`][crate::MatIconButtonToggle].
///
/// If the child passed is an element (a `VTag`), then it is modified to include
/// the appropriate attributes. Otherwise, the child is wrapped in a `span`
/// containing said attributes.
pub struct MatOnIconButtonToggle {}

impl Component for MatOnIconButtonToggle {
    type Message = ();
    type Properties = OnIconButtonToggleProps;

    fn create(_: &Context<Self>) -> Self {
        Self {}
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        let props = ctx.props();
        let children = props
            .children
            .iter()
            .map(|child| match child {
                Html::VTag(vtag) => {
                    let mut vtag: VTag = (*vtag).clone();
                    vtag.add_attribute("slot", SLOT);
                    Html::VTag(Rc::new(vtag))
                }
                _ => {
                    html! {
                         <span slot={SLOT}>
                             {child}
                         </span>
                    }
                }
            })
            .collect::<Html>();

        html! {
             {children}
        }
    }
}
