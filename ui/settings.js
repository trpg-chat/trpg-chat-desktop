const form = document.querySelector('form');
const address = document.querySelector('#address');
const button = document.querySelector('button');
const error = document.querySelector('.error');
const invoke = window.__TAURI__.core.invoke;

function showError(message) {
  error.textContent = message;
  error.hidden = false;
}

async function connect() {
  button.disabled = true;
  address.disabled = true;
  button.textContent = '正在连接…';
  error.hidden = true;
  try {
    await invoke('connect', { address: address.value.trim() });
  } catch (problem) {
    showError(typeof problem === 'string' ? problem : '连接失败，请重试。');
  } finally {
    button.disabled = false;
    address.disabled = false;
    button.textContent = '连接服务器';
  }
}

form.addEventListener('submit', (event) => {
  event.preventDefault();
  if (!button.disabled) void connect();
});

async function loadSettings() {
  button.disabled = true;
  try {
    const settings = await invoke('server_settings');
    address.value = settings.address;
    if (settings.saved) await connect();
  } catch {
    showError('读取服务器设置失败，请重新输入地址。');
  } finally {
    button.disabled = false;
  }
}

void loadSettings();
