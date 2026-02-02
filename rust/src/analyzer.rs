use crate::ast::AstParser;
use crate::language::Language;
use serde_json::Value;

pub struct CodeAnalyzer;

impl CodeAnalyzer {
    pub fn new() -> Self {
        Self
    }

    pub fn analyze(
        &self,
        code: &str,
        _language: Language,
        ast: &Value,
    ) -> Result<super::StaticAnalysisResult, anyhow::Error> {
        let lines: Vec<&str> = code.lines().collect();
        let mut risky_parts = Vec::new();
        let mut potential_bugs = Vec::new();
        let mut silent_assumptions = Vec::new();

        // Analyze for risky patterns
        for (line_num, line) in lines.iter().enumerate() {
            let line = line.trim();
            
            // Check for risky patterns
            if self.is_risky_pattern(line) {
                risky_parts.push(super::RiskyPart {
                    line: line_num + 1,
                    column: 0,
                    reason: self.get_risk_reason(line),
                    severity: self.get_severity(line),
                });
            }

            // Check for potential bugs
            if let Some(bug) = self.detect_bug(line, line_num + 1) {
                potential_bugs.push(bug);
            }

            // Check for silent assumptions
            if let Some(assumption) = self.detect_assumption(line, line_num + 1) {
                silent_assumptions.push(assumption);
            }
        }

        // Calculate risk score (0-1)
        let risk_score = self.calculate_risk_score(&risky_parts, &potential_bugs);

        Ok(super::StaticAnalysisResult {
            risk_score,
            risky_parts,
            potential_bugs,
            silent_assumptions,
        })
    }

    fn is_risky_pattern(&self, line: &str) -> bool {
        // Detect risky patterns
        line.contains("eval(")
            || line.contains("exec(")
            || line.contains("unsafe")
            || line.contains("unwrap()")
            || line.contains("expect(")
            || line.contains("TODO")
            || line.contains("FIXME")
            || line.contains("XXX")
            || line.contains("unsafe_cast")
            || line.contains("as any")
            || line.contains("as unknown")
    }

    fn get_risk_reason(&self, line: &str) -> String {
        if line.contains("eval(") || line.contains("exec(") {
            "Code injection risk: dynamic code execution".to_string()
        } else if line.contains("unsafe") {
            "Unsafe operation detected".to_string()
        } else if line.contains("unwrap()") || line.contains("expect(") {
            "Potential panic: unchecked error handling".to_string()
        } else if line.contains("TODO") || line.contains("FIXME") {
            "Incomplete implementation".to_string()
        } else if line.contains("as any") || line.contains("as unknown") {
            "Type safety bypass".to_string()
        } else {
            "Risky pattern detected".to_string()
        }
    }

    fn get_severity(&self, line: &str) -> String {
        if line.contains("eval(") || line.contains("exec(") {
            "critical".to_string()
        } else if line.contains("unsafe") || line.contains("unwrap()") {
            "high".to_string()
        } else {
            "medium".to_string()
        }
    }

    fn detect_bug(&self, line: &str, line_num: usize) -> Option<super::PotentialBug> {
        // Detect common bug patterns
        if line.contains("==") && !line.contains("===") && !line.contains("!=") {
            // Potential type coercion bug
            Some(super::PotentialBug {
                line: line_num,
                column: 0,
                bug_type: "Type Coercion".to_string(),
                description: "Using == instead of === may cause unexpected type coercion".to_string(),
                confidence: 0.7,
            })
        } else if line.contains("i++") || line.contains("i--") {
            // Potential off-by-one
            Some(super::PotentialBug {
                line: line_num,
                column: 0,
                bug_type: "Off-by-one Risk".to_string(),
                description: "Increment/decrement operations may cause off-by-one errors".to_string(),
                confidence: 0.5,
            })
        } else if line.contains("null") && !line.contains("null") {
            // Potential null reference
            Some(super::PotentialBug {
                line: line_num,
                column: 0,
                bug_type: "Null Reference".to_string(),
                description: "Potential null/undefined reference without null check".to_string(),
                confidence: 0.6,
            })
        } else {
            None
        }
    }

    fn detect_assumption(&self, line: &str, line_num: usize) -> Option<super::Assumption> {
        // Detect silent assumptions
        if line.contains("get(") || line.contains("[]") {
            Some(super::Assumption {
                line: line_num,
                assumption: "Assumes key/index exists".to_string(),
                impact: "May throw exception if key/index is missing".to_string(),
            })
        } else if line.contains("parseInt") || line.contains("parseFloat") {
            Some(super::Assumption {
                line: line_num,
                assumption: "Assumes string is valid number".to_string(),
                impact: "May return NaN or throw exception".to_string(),
            })
        } else if line.contains("/") && !line.contains("//") {
            Some(super::Assumption {
                line: line_num,
                assumption: "Assumes divisor is non-zero".to_string(),
                impact: "May cause division by zero error".to_string(),
            })
        } else {
            None
        }
    }

    fn calculate_risk_score(
        &self,
        risky_parts: &[super::RiskyPart],
        potential_bugs: &[super::PotentialBug],
    ) -> f64 {
        let mut score = 0.0;

        for part in risky_parts {
            match part.severity.as_str() {
                "critical" => score += 0.3,
                "high" => score += 0.2,
                "medium" => score += 0.1,
                _ => score += 0.05,
            }
        }

        for bug in potential_bugs {
            score += bug.confidence * 0.1;
        }

        score.min(1.0)
    }
}

impl Default for CodeAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}
