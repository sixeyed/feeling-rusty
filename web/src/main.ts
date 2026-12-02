import './app.css';
import App from './App.svelte';
import { setApi } from './lib/api';
import { httpApi } from './lib/http';

setApi(httpApi);

const app = new App({ target: document.getElementById('app')! });

export default app;
