import { createSignal, Show } from "solid-js";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

type InputMode = "keyboard" | "controller";

export default function App() {
  const [roverIP, setRoverIP] = createSignal("localhost");
  const [isConnected, setIsConnected] = createSignal(false);
  const videoSrc = () => "http://" + roverIP() + ":8080/stream";
  const [inputMode, setInputMode] = createSignal<InputMode>("controller");

  async function changeInputMethod(method: InputMode) {
    setInputMode(method);
    try {
      const response = await invoke("set_input_method", { method });
      console.log(response);
    } catch (error) {
      console.error("Failed to change input method:", error);
    }
  }

  async function connectToRover() {
    if (!roverIP()) {
      console.error("Please enter an IP address");
      return;
    }

    try {
      const response = await invoke("update_rover_ip", { ip: roverIP() });
      console.log(response);
      setIsConnected(true);
    } catch (error) {
      console.error("Failed to connect to rover:", error);
      setIsConnected(false);
    }
  }

  return (
    <div class="flex h-screen w-screen flex-col items-center justify-center bg-gray-900 p-4">
      <div class="w-full max-w-3xl space-y-4">
        {/* Input Field for Rover IP Address */}
        <div class="flex space-x-2">
          <input
            type="text"
            placeholder="Enter Rover IP Address..."
            class="flex-1 rounded-lg border border-gray-700 bg-gray-800 p-3 text-white outline-none focus:ring-2 focus:ring-blue-500"
            value={roverIP()}
            onInput={(e) => setRoverIP(e.currentTarget.value)}
          />
          <button
            class={`px-6 py-2 rounded-lg text-white transition ${
              isConnected()
                ? "bg-green-600 hover:bg-green-700"
                : "bg-blue-500 hover:bg-blue-600"
            }`}
            onClick={connectToRover}
          >
            <Show when={isConnected()} fallback={<p>Connect</p>}>
              <p>Connected</p>
            </Show>
          </button>
        </div>

        <div class="flex justify-center space-x-4">
          <button
            class={`px-6 py-2 rounded-lg text-white transition ${
              inputMode() === "keyboard"
                ? "bg-blue-500"
                : "bg-gray-700 hover:bg-gray-600"
            }`}
            onClick={() => changeInputMethod("keyboard")}
          >
            Keyboard
          </button>
          <button
            class={`px-6 py-2 rounded-lg text-white transition ${
              inputMode() === "controller"
                ? "bg-blue-500"
                : "bg-gray-700 hover:bg-gray-600"
            }`}
            onClick={() => changeInputMethod("controller")}
          >
            Controller
          </button>
        </div>

        {/* Rover Feed Box */}
        <div class="rounded-lg bg-gray-800 p-4 shadow-lg">
          <h1 class="mb-2 text-center text-xl font-semibold text-white">
            Rover Feed {roverIP() && `- ${roverIP()}`}
          </h1>
          <div class="relative flex h-80 w-full items-center justify-center rounded-md bg-black">
            <Show
              when={videoSrc()}
              fallback={<p class="text-gray-400">Waiting for video feed...</p>}
            >
              <video
                src={videoSrc()}
                class="h-full w-full rounded-md object-cover"
                autoplay
                muted
              />
            </Show>
          </div>
        </div>
      </div>
    </div>
  );
}
