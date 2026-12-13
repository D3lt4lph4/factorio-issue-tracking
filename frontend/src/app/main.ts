// Starts the Vue application and loads the global theme. It must not contain components, API calls or state.
import { createApp } from "vue";
import App from "./App.vue";
import "./theme.css";

createApp(App).mount("#app");
