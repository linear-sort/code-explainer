import React from 'react'
import './CodeEditor.css'

interface CodeEditorProps {
  code: string
  language: string
  onCodeChange: (code: string) => void
}

const CodeEditor: React.FC<CodeEditorProps> = ({
  code,
  language,
  onCodeChange,
}) => {
  return (
    <div className="code-editor">
      <label className="code-editor-label">Paste your code here:</label>
      <textarea
        className="code-textarea"
        value={code}
        onChange={(e) => onCodeChange(e.target.value)}
        placeholder={`Enter your ${language} code here...`}
        spellCheck={false}
      />
    </div>
  )
}

export default CodeEditor
