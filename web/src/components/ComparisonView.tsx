import React from 'react'
import './ComparisonView.css'

interface ComparisonData {
  static_analysis: {
    risk_score: number
    risky_parts: Array<{
      line: number
      reason: string
      severity: string
    }>
    potential_bugs: Array<{
      line: number
      bug_type: string
      description: string
      confidence: number
    }>
    silent_assumptions: Array<{
      line: number
      assumption: string
      impact: string
    }>
  }
  llm_explanation: string
  comparison: {
    agreement: string
    static_findings: number
    llm_insights: number
  }
}

interface ComparisonViewProps {
  data: ComparisonData
}

const ComparisonView: React.FC<ComparisonViewProps> = ({ data }) => {
  return (
    <div className="comparison-view">
      <h2 className="panel-title">Static Analysis vs LLM Comparison</h2>

      <div className="comparison-summary">
        <div className="summary-card">
          <h3>Static Analysis</h3>
          <div className="metric">
            <span className="metric-label">Risk Score:</span>
            <span className="metric-value">
              {(data.static_analysis.risk_score * 100).toFixed(0)}%
            </span>
          </div>
          <div className="metric">
            <span className="metric-label">Findings:</span>
            <span className="metric-value">
              {data.comparison.static_findings}
            </span>
          </div>
        </div>

        <div className="summary-card">
          <h3>LLM Analysis</h3>
          <div className="metric">
            <span className="metric-label">Insights:</span>
            <span className="metric-value">
              {data.comparison.llm_insights}
            </span>
          </div>
          <div className="metric">
            <span className="metric-label">Agreement:</span>
            <span className="metric-value">{data.comparison.agreement}</span>
          </div>
        </div>
      </div>

      <div className="comparison-sections">
        <div className="section">
          <h3>🔴 Risky Parts (Static Analysis)</h3>
          {data.static_analysis.risky_parts.length > 0 ? (
            <ul className="findings-list">
              {data.static_analysis.risky_parts.map((part, i) => (
                <li key={i} className={`finding severity-${part.severity}`}>
                  <strong>Line {part.line}:</strong> {part.reason}
                  <span className="severity-badge">{part.severity}</span>
                </li>
              ))}
            </ul>
          ) : (
            <p className="no-findings">No risky parts detected</p>
          )}
        </div>

        <div className="section">
          <h3>🐛 Potential Bugs (Static Analysis)</h3>
          {data.static_analysis.potential_bugs.length > 0 ? (
            <ul className="findings-list">
              {data.static_analysis.potential_bugs.map((bug, i) => (
                <li key={i} className="finding">
                  <strong>Line {bug.line}:</strong> {bug.bug_type} -{' '}
                  {bug.description}
                  <span className="confidence-badge">
                    {(bug.confidence * 100).toFixed(0)}%
                  </span>
                </li>
              ))}
            </ul>
          ) : (
            <p className="no-findings">No bugs detected</p>
          )}
        </div>

        <div className="section">
          <h3>🤫 Silent Assumptions (Static Analysis)</h3>
          {data.static_analysis.silent_assumptions.length > 0 ? (
            <ul className="findings-list">
              {data.static_analysis.silent_assumptions.map((assumption, i) => (
                <li key={i} className="finding">
                  <strong>Line {assumption.line}:</strong>{' '}
                  {assumption.assumption}
                  <div className="impact">{assumption.impact}</div>
                </li>
              ))}
            </ul>
          ) : (
            <p className="no-findings">No assumptions detected</p>
          )}
        </div>

        <div className="section">
          <h3>💡 LLM Explanation</h3>
          <div className="llm-explanation">
            {data.llm_explanation.split('\n').map((line, i) => (
              <p key={i}>{line || '\u00A0'}</p>
            ))}
          </div>
        </div>
      </div>
    </div>
  )
}

export default ComparisonView
