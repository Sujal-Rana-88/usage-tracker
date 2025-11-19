# Usage Tracker Desktop app
- User can run this website and track all of the time spent on different apps, websites etc. it will store everything locally, & nothing will be sented to the server, user can also see how much time they spented in particular time frame, it will show percentages.
## 🛠️ Prerequisites

Before running the project, ensure you have the following installed:

* **[Rust](https://www.rust-lang.org/tools/install):** Required to compile the backend.
* **[Node.js](https://nodejs.org/):** Required to build the frontend.
* **C++ Build Tools:** You need specific tools depending on your OS:
    * **Windows:** Install "Desktop development with C++" via the [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/).
    * **Linux (Debian/Ubuntu):**
        ```bash
        sudo apt install build-essential libwebkit2gtk-4.0-dev libssl-dev
        ```
    * **macOS:**
        ```bash
        xcode-select --install
        ```
## Installation

```
    cd frontend
    npm install
    cd .. 
```
## Run in Development mode
```
    cargo tauri dev
```