import React, { useState } from 'react'
import CodeEditor from './components/CodeEditor'
import ExplanationPanel from './components/ExplanationPanel'
import LanguageSelector from './components/LanguageSelector'
import ComparisonView from './components/ComparisonView'
import './App.css'

type Explanation = {
  question: string
  explanation: string
}

type ComparisonData = {
  static_analysis: any
  llm_explanation: string
  comparison: any
}

function App() {
  const [code, setCode] = useState('')
  const [language, setLanguage] = useState('javascript')
  const [explanations, setExplanations] = useState<Explanation[]>([])
  const [isLoading, setIsLoading] = useState(false)
  const [comparisonData, setComparisonData] = useState<ComparisonData | null>(null)
  const [showComparison, setShowComparison] = useState(false)

  const handleAnalyze = async () => {
    if (!code.trim()) {
      alert('Please enter some code to analyze')
      return
    }

    setIsLoading(true)
    setExplanations([])
    setComparisonData(null)

    try {
      const response = await fetch('http://localhost:3002/api/explain', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
        body: JSON.stringify({
          code,
          language,
          questions: [
            'What is the riskiest part of this code?',
            'Where would bugs hide?',
            'What assumption does this code silently make?',
          ],
        }),
      })

      if (!response.ok) {
        throw new Error('Failed to analyze code')
      }

      const reader = response.body?.getReader()
      const decoder = new TextDecoder()

      if (!reader) {
        throw new Error('No response body')
      }

      let buffer = ''
      const newExplanations: Explanation[] = []

      while (true) {
        const { done, value } = await reader.read()
        if (done) break

        buffer += decoder.decode(value, { stream: true })
        const lines = buffer.split('\n')
        buffer = lines.pop() || ''

        for (const line of lines) {
          if (line.startsWith('data: ')) {
            try {
              const data = JSON.parse(line.slice(6))
              newExplanations.push({
                question: data.question,
                explanation: data.explanation,
              })
              setExplanations([...newExplanations])
            } catch (e) {
              console.error('Failed to parse SSE data:', e)
            }
          }
        }
      }
    } catch (error) {
      console.error('Error analyzing code:', error)
      alert('Failed to analyze code. Make sure the Python service is running.')
    } finally {
      setIsLoading(false)
    }
  }

  const handleCompare = async () => {
    if (!code.trim()) {
      alert('Please enter some code to analyze')
      return
    }

    setIsLoading(true)
    setShowComparison(true)

    try {
      const response = await fetch('http://localhost:3002/api/compare', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
        body: JSON.stringify({
          code,
          language,
        }),
      })

      if (!response.ok) {
        throw new Error('Failed to compare explanations')
      }

      const data = await response.json()
      setComparisonData(data)
    } catch (error) {
      console.error('Error comparing explanations:', error)
      alert('Failed to compare explanations. Make sure the Python service is running.')
    } finally {
      setIsLoading(false)
    }
  }

  return (
    <div className="app">
      <header className="app-header">
        <h1>🔍 Explain My Code</h1>
        <p>Discover risks, bugs, and silent assumptions in your code</p>
      </header>

      <div className="app-container">
        <div className="left-panel">
          <LanguageSelector
            language={language}
            onLanguageChange={setLanguage}
          />
          <CodeEditor
            code={code}
            language={language}
            onCodeChange={setCode}
          />
          <div className="button-group">
            <button
              className="btn btn-primary"
              onClick={handleAnalyze}
              disabled={isLoading}
            >
              {isLoading ? 'Analyzing...' : 'Analyze Code'}
            </button>
            <button
              className="btn btn-secondary"
              onClick={handleCompare}
              disabled={isLoading}
            >
              Compare Analysis
            </button>
          </div>
        </div>

        <div className="right-panel">
          {showComparison && comparisonData ? (
            <ComparisonView data={comparisonData} />
          ) : (
            <ExplanationPanel
              explanations={explanations}
              isLoading={isLoading}
            />
          )}
        </div>
      </div>
    </div>
  )
}

export default App
