use crate::language::Language;
use serde_json::Value;
use tree_sitter::Parser;

pub struct AstParser {
    parser: Parser,
}

impl AstParser {
    pub fn new() -> Self {
        let mut parser = Parser::new();
        Self { parser }
    }

    pub fn parse_and_normalize(
        &self,
        code: &str,
        language: Language,
    ) -> Result<Value, anyhow::Error> {
        let ts_language = language.get_tree_sitter_language();
        self.parser
            .set_language(ts_language)
            .map_err(|e| anyhow::anyhow!("Failed to set language: {:?}", e))?;

        let tree = self
            .parser
            .parse(code, None)
            .ok_or_else(|| anyhow::anyhow!("Failed to parse code"))?;

        let normalized = self.normalize_tree(&tree, code, language)?;
        Ok(normalized)
    }

    fn normalize_tree(
        &self,
        tree: &tree_sitter::Tree,
        source: &str,
        _language: Language,
    ) -> Result<Value, anyhow::Error> {
        let root_node = tree.root_node();
        let normalized = self.node_to_json(&root_node, source)?;
        Ok(normalized)
    }

    fn node_to_json(
        &self,
        node: &tree_sitter::Node,
        source: &str,
    ) -> Result<Value, anyhow::Error> {
        let mut obj = serde_json::Map::new();

        // Normalize node type to language-agnostic concepts
        let normalized_type = self.normalize_node_type(node.kind());
        obj.insert("type".to_string(), Value::String(normalized_type));

        if node.child_count() == 0 {
            // Leaf node - include the actual text
            let text = node.utf8_text(source.as_bytes())?;
            obj.insert("value".to_string(), Value::String(text.to_string()));
        } else {
            // Internal node - include children
            let mut children = Vec::new();
            let mut cursor = node.walk();
            for child in node.children(&mut cursor) {
                children.push(self.node_to_json(&child, source)?);
            }
            obj.insert("children".to_string(), Value::Array(children));
        }

        // Add position information
        let mut position = serde_json::Map::new();
        position.insert("start_line".to_string(), Value::Number(node.start_position().row.into()));
        position.insert("start_column".to_string(), Value::Number(node.start_position().column.into()));
        position.insert("end_line".to_string(), Value::Number(node.end_position().row.into()));
        position.insert("end_column".to_string(), Value::Number(node.end_position().column.into()));
        obj.insert("position".to_string(), Value::Object(position));

        Ok(Value::Object(obj))
    }

    fn normalize_node_type(&self, node_type: &str) -> String {
        // Normalize language-specific node types to universal concepts
        match node_type {
            // Functions
            "function_declaration" | "function" | "function_definition" | "method_declaration" => {
                "function".to_string()
            }
            // Variables
            "variable_declaration" | "let_declaration" | "const_declaration" | "var_declaration" => {
                "variable".to_string()
            }
            // Control flow
            "if_statement" | "if" => "conditional".to_string(),
            "for_statement" | "for" | "while_statement" | "while" => "loop".to_string(),
            // Expressions
            "call_expression" | "call" => "call".to_string(),
            "binary_expression" | "binary_operator" => "binary_operation".to_string(),
            // Types
            "type_identifier" | "identifier" => "identifier".to_string(),
            _ => node_type.to_string(),
        }
    }
}

impl Default for AstParser {
    fn default() -> Self {
        Self::new()
    }
}
