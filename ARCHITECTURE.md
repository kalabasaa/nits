## How nits works

nits follows a modular architecture where each command is handled by its respective module.

1. **User Input** - The user executes a command through the terminal.
2. **Application Entry** - `main.rs` starts the application and handles errors.
3. **Command Processing** - `cli/` parses the command and dispatches it to the appropriate module.
4. **Module Execution** - The selected module performs the requested operation:
   - `network/` handles network inspection and monitoring.
   - `security/` handles security testing and vulnerability analysis.
5. **Shared Functionality** - `core/` provides shared functionality such as error handling and terminal output.
6. **Results** - The application displays the results in the terminal or generates a scan report.

### Security Scan Workflow

When a user executes `nits scan <url>`, the security engine:

1. Validates the target URL.
2. Loads the applicable OWASP test definitions.
3. Executes the available security tests.
4. Sends HTTP requests and collects responses.
5. Analyzes responses for potential vulnerabilities.
6. Collects findings, including severity and remediation guidance.
7. Generates and displays the scan report.

Individual OWASP categories can also be tested independently using `nits scan a1 <url>` through `nits scan a10 <url>`.

### Architecture Principles

- **Modular:** Each module has a specific responsibility.
- **Independent:** Commands execute without initializing unrelated modules.
- **Extensible:** New commands and security tests can be added without restructuring the entire application.
- **Maintainable:** Responsibilities are separated to make testing, debugging, and future development easier.