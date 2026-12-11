import { BrowserRouter, Route, Routes } from "react-router-dom";
import Admin_HomeScreen from "./screens/Admin_HomeScreen";
import Admin_NavBar from "./components/Admin_NavBar";

function App() {
  return (
    <main>
      <BrowserRouter>
        <Admin_NavBar />
        <div className="min-h-screen w-full flex items-center justify-center">
          <Routes>
            <Route path="/" element={<Admin_HomeScreen />} />
          </Routes>
        </div>
      </BrowserRouter>
    </main>
  );
}

export default App;
