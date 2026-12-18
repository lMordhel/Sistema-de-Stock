import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";

function App() {
  const [greeting, setGreeting] = useState("");

  async function greet() {
    setGreeting(await invoke("greet", { name: "Sistema de Stock" }));
  }

  return (
    <main className="flex min-h-screen flex-col items-center justify-center gap-6 bg-slate-100 text-slate-900">
      <h1 className="text-3xl font-bold">Sistema de Stock</h1>
      <p className="text-slate-600">Tauri 2 + React + TypeScript + SQLx</p>
      <button
        type="button"
        className="rounded-lg bg-blue-600 px-4 py-2 font-medium text-white hover:bg-blue-700"
        onClick={greet}
      >
        Probar comando Rust
      </button>
      {greeting && <p className="font-mono text-sm">{greeting}</p>}
    </main>
  );
}

export default App;
