import { createSignal, Show } from "solid-js";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

type InputMode = "keyboard" | "controller";

export default function App() {
  const [roverIP, setRoverIP] = createSignal("localhost");
  const [isConnected, setIsConnected] = createSignal(false);
  const [streamAvailable, setStreamAvailable] = createSignal(false);
  const videoSrc = () => `http://${roverIP()}:8080/stream`;
  const [inputMode, setInputMode] = createSignal<InputMode>("controller");

  async function checkStream() {
    if (isConnected()) {
      try {
        const response = await fetch(`http://${roverIP()}:8080/stream`, {
          method: 'HEAD',
          mode: 'no-cors', 
        });
        setStreamAvailable(true);
      } catch (error) {
        setStreamAvailable(false);
        console.error("Stream not available:", error);
      }
    }
  }
  
  function handleImageError() {
    setStreamAvailable(false);
    console.error("Failed to load stream");
  }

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
      checkStream();
    } catch (error) {
      console.error("Failed to connect to rover:", error);
      setIsConnected(false);
      setStreamAvailable(false);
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
              when={isConnected() && videoSrc()}
              fallback={
                <div class="text-center text-gray-400">
                  <p>{isConnected() ? "Waiting for video feed..." : "Connect to see video feed"}</p>
                  {isConnected() && (
                    <button 
                      onClick={checkStream}
                      class="mt-2 px-4 py-1 text-sm bg-blue-600 rounded-md hover:bg-blue-700"
                    >
                      Retry Connection
                    </button>
                  )}
                </div>
              }
            >
              <img
                src={videoSrc()}
                class="h-full w-full rounded-md object-contain"
                alt="Rover camera feed"
                onError={handleImageError}
              />
            </Show>
          </div>
        </div>
      </div>
    </div>
  );
}