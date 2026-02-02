import React from 'react'
import './ExplanationPanel.css'

interface Explanation {
  question: string
  explanation: string
}

interface ExplanationPanelProps {
  explanations: Explanation[]
  isLoading: boolean
}

const ExplanationPanel: React.FC<ExplanationPanelProps> = ({
  explanations,
  isLoading,
}) => {
  if (isLoading && explanations.length === 0) {
    return (
      <div className="explanation-panel">
        <div className="loading-state">
          <div className="spinner"></div>
          <p>Analyzing your code...</p>
        </div>
      </div>
    )
  }

  if (explanations.length === 0) {
    return (
      <div className="explanation-panel">
        <div className="empty-state">
          <h3>📝 Ready to Analyze</h3>
          <p>Paste your code and click "Analyze Code" to get insights about:</p>
          <ul>
            <li>🔴 Risky parts of your code</li>
            <li>🐛 Where bugs might hide</li>
            <li>🤫 Silent assumptions</li>
          </ul>
        </div>
      </div>
    )
  }

  return (
    <div className="explanation-panel">
      <h2 className="panel-title">Code Analysis</h2>
      <div className="explanations-list">
        {explanations.map((explanation, index) => (
          <div key={index} className="explanation-item">
            <h3 className="explanation-question">{explanation.question}</h3>
            <div className="explanation-content">
              {explanation.explanation.split('\n').map((line, i) => (
                <p key={i}>{line || '\u00A0'}</p>
              ))}
            </div>
          </div>
        ))}
        {isLoading && (
          <div className="loading-indicator">
            <div className="spinner small"></div>
            <span>Generating more insights...</span>
          </div>
        )}
      </div>
    </div>
  )
}

export default ExplanationPanel
