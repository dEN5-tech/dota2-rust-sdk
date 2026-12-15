use quote::quote;
use rstml::{
    node::{CustomNode, Node, NodeAttribute, NodeElement},
    parse2,
};

/// Serializes a single `rstml` node tree into a Dota 2 Panorama XML string.
fn render_panorama_node<C: CustomNode>(node: &Node<C>, out: &mut String) -> Result<(), String> {
    match node {
        Node::Element(element) => render_panorama_element(element, out),
        Node::Text(text) => {
            out.push_str(&text.value_string());
            Ok(())
        }
        Node::RawText(raw) => {
            out.push_str(&raw.to_string_best());
            Ok(())
        }
        Node::Fragment(fragment) => {
            for child in &fragment.children {
                render_panorama_node(child, out)?;
            }
            Ok(())
        }
        Node::Comment(comment) => {
            out.push_str("<!-- ");
            out.push_str(&comment.value.to_string_best());
            out.push_str(" -->");
            Ok(())
        }
        Node::Doctype(_) => Ok(()),
        Node::Block(_) => Err("dynamic Rust blocks are not supported in static Panorama XML".into()),
        Node::Custom(_) => Err("custom nodes are not supported in static Panorama XML".into()),
    }
}

/// Renders a Panorama XML element (`Panel`, `Label`, `Button`, `CustomUIElement`, etc.)
/// along with its attributes and child nodes.
fn render_panorama_element<C: CustomNode>(
    element: &NodeElement<C>,
    out: &mut String,
) -> Result<(), String> {
    let tag_name = element.name().to_string();
    out.push('<');
    out.push_str(&tag_name);

    for attr in element.attributes() {
        if let NodeAttribute::Attribute(keyed) = attr {
            let key = keyed.key.to_string();
            out.push(' ');
            out.push_str(&key);
            if let Some(expr) = keyed.value() {
                let raw_val = quote!(#expr).to_string();
                let normalized = raw_val.trim_matches('"');
                out.push_str("=\"");
                out.push_str(normalized);
                out.push('"');
            }
        }
    }

    if element.children.is_empty() {
        out.push_str(" />");
        return Ok(());
    }

    out.push('>');
    for child in &element.children {
        render_panorama_node(child, out)?;
    }
    out.push_str("</");
    out.push_str(&tag_name);
    out.push('>');
    Ok(())
}

/// Converts RSX tokens into a full `<root>...</root>` Panorama XML layout document.
pub fn build_panorama_layout(tokens: proc_macro2::TokenStream) -> Result<String, String> {
    let nodes = parse2(tokens).map_err(|err| format!("panorama RSX parse error: {err}"))?;
    let mut xml_output = String::from("<root>\n");
    for node in &nodes {
        out_indent(&mut xml_output, 1);
        render_panorama_node(node, &mut xml_output)?;
        xml_output.push('\n');
    }
    xml_output.push_str("</root>\n");
    Ok(xml_output)
}

fn out_indent(out: &mut String, level: usize) {
    for _ in 0..level {
        out.push('\t');
    }
}

#[cfg(test)]
mod tests {
    use super::build_panorama_layout;
    use quote::quote;

    #[test]
    fn builds_manifest_and_hud_panel() {
        let tokens = quote! {
            <Panel>
                <CustomUIElement type="Hud" layoutfile="file://{resources}/layout/custom_game/poe_move.xml" />
            </Panel>
        };
        let xml = build_panorama_layout(tokens).expect("valid panorama RSX");
        assert!(xml.starts_with("<root>\n"));
        assert!(xml.contains("<CustomUIElement type=\"Hud\" layoutfile=\"file://{resources}/layout/custom_game/poe_move.xml\" />"));
        assert!(xml.ends_with("</root>\n"));
    }

    #[test]
    fn builds_scripts_and_text_panel() {
        let tokens = quote! {
            <scripts>
                <include src="file://{resources}/scripts/custom_game/poe_move.js" />
            </scripts>
            <Panel hittest="false" style="width:100%;height:100%;">
                <Label text="Hello Panorama" />
            </Panel>
        };
        let xml = build_panorama_layout(tokens).expect("valid panorama RSX");
        assert!(xml.contains("<include src=\"file://{resources}/scripts/custom_game/poe_move.js\" />"));
        assert!(xml.contains("<Label text=\"Hello Panorama\" />"));
    }
}
