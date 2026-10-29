import { useState } from "react";
import "./App.css";
import "mathlive";

function App() {
  const [ value, setValue ] = useState("f(x) = \\frac{x}{2}");
  
  return (
    <main className="container">
      <math-field className="text-4xl" onInput={(evt: any) => setValue(evt.target.value)}>
        {value}
      </math-field>

      <p className="text-4xl">
        <strong>Output:</strong> {value}
      </p>
    </main>
  );
}

export default App;
