### Input
Usage: `issue2md URL [FILE]`
Argument 1: Github issue URL
Example: https://github.com/microsoft/vscode/issues/60579

Argument 2: File name
Example: issue.md

### Control Flow

1. Get `owner`, `repo`, and `issue_number`
owner: microsoft
repo: vscode
issue_number: 60579

`*github.com/{owner}/{repo}/issues/{issue_number}*`

2. Get relevant JSON

Endpoints:
GET /repos/{owner}/{repo}/issues/{issue_number}
GET /repos/{owner}/{repo}/issues/{issue_number}/comments
GET /repos/{owner}/{repo}/issues/{issue_number}/events
GET /repos/{owner}/{repo}/issues/{issue_number}/timeline
GET /repos/{owner}/{repo}/issues/{issue_number}/labels
GET /repos/{owner}/{repo}/issues/{issue_number}/reactions

3. Parse JSON into Markdown document

4. Save Markdown document to file

### Output

No terminal output except for errors, saves markdown document to file
