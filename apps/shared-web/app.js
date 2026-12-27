await (window.__AGENTODO_CONFIG_READY__ || Promise.resolve(window.__AGENTODO_CONFIG__ || null));

const searchParams = new URLSearchParams(window.location.search);
const queryBaseUrl = searchParams.get("baseUrl");
const configBaseUrl = window.__AGENTODO_CONFIG__?.base_url || window.__AGENTODO_CONFIG__?.baseUrl;
const desktopBaseUrl = window.agentodoDesktop?.baseUrl;
const runtimeLabel =
  window.agentodoDesktop?.runtime ||
  window.__AGENTODO_CONFIG__?.runtime ||
  (window.__TAURI__ ? "tauri" : "web");
const baseUrl = queryBaseUrl || desktopBaseUrl || configBaseUrl || "http://127.0.0.1:7331";

const state = {
  editingId: null,
  todos: [],
  stats: null,
};

const elements = {
  baseUrl: document.querySelector("#base-url"),
  runtimeLabel: document.querySelector("#runtime-label"),
  dataFile: document.querySelector("#data-file"),
  healthBadge: document.querySelector("#health-badge"),
  message: document.querySelector("#message"),
  todoForm: document.querySelector("#todo-form"),
  formTitle: document.querySelector("#form-title"),
  formSubtitle: document.querySelector("#form-subtitle"),
  editingIndicator: document.querySelector("#editing-indicator"),
  submitButton: document.querySelector("#submit-button"),
  cancelEdit: document.querySelector("#cancel-edit"),
  title: document.querySelector("#title"),
  description: document.querySelector("#description"),
  priority: document.querySelector("#priority"),
  source: document.querySelector("#source"),
  tags: document.querySelector("#tags"),
  filtersForm: document.querySelector("#filters-form"),
  filterSearch: document.querySelector("#filter-search"),
  filterStatus: document.querySelector("#filter-status"),
  filterSource: document.querySelector("#filter-source"),
  filterTag: document.querySelector("#filter-tag"),
  refresh: document.querySelector("#refresh"),
  seedDemo: document.querySelector("#seed-demo"),
  clearCompleted: document.querySelector("#clear-completed"),
  todoList: document.querySelector("#todo-list"),
  statTotal: document.querySelector("#stat-total"),
  statOpen: document.querySelector("#stat-open"),
  statInProgress: document.querySelector("#stat-in-progress"),
  statDone: document.querySelector("#stat-done"),
  statHigh: document.querySelector("#stat-high"),
  statCritical: document.querySelector("#stat-critical"),
  sourceHuman: document.querySelector("#source-human"),
  sourceAgent: document.querySelector("#source-agent"),
  sourceAutomation: document.querySelector("#source-automation"),
  topTags: document.querySelector("#top-tags"),
};

elements.baseUrl.textContent = baseUrl;
elements.runtimeLabel.textContent = runtimeLabel;

async function request(path, init = {}) {
  const headers = {
    ...(init.body ? { "content-type": "application/json" } : {}),
    ...(init.headers || {}),
  };
  const response = await fetch(`${baseUrl}${path}`, { ...init, headers });
  const data = await response.json().catch(() => null);

  if (!response.ok) {
    const message = data?.error?.message || response.statusText || "Request failed";
    throw new Error(message);
  }

  return data?.data;
}

function showMessage(message, tone = "info") {
  elements.message.hidden = false;
  elements.message.dataset.tone = tone;
  elements.message.textContent = message;
}

function hideMessage() {
  elements.message.hidden = true;
  elements.message.textContent = "";
  delete elements.message.dataset.tone;
}

function setHealth(healthy, label) {
  elements.healthBadge.textContent = label;
  elements.healthBadge.className = `badge ${healthy ? "badge-ok" : "badge-error"}`;
}

function currentFilters() {
  return {
    search: elements.filterSearch.value.trim(),
    status: elements.filterStatus.value,
    source: elements.filterSource.value,
    tag: elements.filterTag.value.trim(),
  };
}

function buildTodoQuery() {
  const filters = currentFilters();
  const query = new URLSearchParams();

  if (filters.search) {
    query.set("search", filters.search);
  }
  if (filters.tag) {
    query.set("tag", filters.tag);
  }
  if (filters.status !== "all") {
    query.set("status", filters.status);
  }
  if (filters.source !== "all") {
    query.set("source", filters.source);
  }

  const stringified = query.toString();
  return stringified ? `?${stringified}` : "";
}

function renderStats(stats) {
  state.stats = stats;
  elements.statTotal.textContent = String(stats.total);
  elements.statOpen.textContent = String(stats.open);
  elements.statInProgress.textContent = String(stats.in_progress);
  elements.statDone.textContent = String(stats.done);
  elements.statHigh.textContent = String(stats.high_priority);
  elements.statCritical.textContent = String(stats.critical_priority);
  elements.sourceHuman.textContent = String(stats.by_source.human);
  elements.sourceAgent.textContent = String(stats.by_source.agent);
  elements.sourceAutomation.textContent = String(stats.by_source.automation);

  elements.topTags.innerHTML = stats.top_tags.length
    ? stats.top_tags
        .map(
          (bucket) =>
            `<span class="tag-chip">#${escapeHtml(bucket.tag)} <strong>${bucket.count}</strong></span>`,
        )
        .join("")
    : `<span class="tag-chip">还没有标签</span>`;
}

function renderTodos(items) {
  state.todos = items;

  if (!items.length) {
    elements.todoList.innerHTML = `
      <li class="todo-card">
        <div class="todo-title">没有匹配的待办</div>
        <p class="todo-description">可以调整筛选条件，或者先注入示例数据。</p>
      </li>
    `;
    return;
  }

  elements.todoList.innerHTML = items
    .map((item) => {
      const statusActions = renderStatusActions(item);
      const description = item.description
        ? `<p class="todo-description">${escapeHtml(item.description)}</p>`
        : "";
      const tags = item.tags
        .map((tag) => `<span class="pill">#${escapeHtml(tag)}</span>`)
        .join("");
      const updatedAt = formatDate(item.updated_at);

      return `
        <li class="todo-card">
          <div class="todo-top">
            <div>
              <div class="todo-title">${escapeHtml(item.title)}</div>
              <div class="todo-meta">Updated ${updatedAt}</div>
            </div>
            <span class="badge status-${item.status}">${item.status}</span>
          </div>
          ${description}
          <div class="todo-meta">
            <span class="pill">${item.priority}</span>
            <span class="pill">${item.source}</span>
            ${tags}
          </div>
          <div class="todo-actions">
            <span class="todo-id">${item.id}</span>
            <div class="todo-action-buttons">
              ${statusActions}
              <button class="mini-action" data-action="edit" data-id="${item.id}">编辑</button>
              <button class="mini-action ghost-danger" data-action="delete" data-id="${item.id}">删除</button>
            </div>
          </div>
        </li>
      `;
    })
    .join("");
}

function renderStatusActions(item) {
  if (item.status === "open") {
    return `
      <button class="mini-action" data-action="status" data-id="${item.id}" data-status-target="in_progress">开始</button>
      <button class="mini-action" data-action="status" data-id="${item.id}" data-status-target="done">完成</button>
    `;
  }

  if (item.status === "in_progress") {
    return `
      <button class="mini-action" data-action="status" data-id="${item.id}" data-status-target="open">重开</button>
      <button class="mini-action" data-action="status" data-id="${item.id}" data-status-target="done">完成</button>
    `;
  }

  return `
    <button class="mini-action" data-action="status" data-id="${item.id}" data-status-target="open">重新打开</button>
  `;
}

function formatDate(value) {
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) {
    return value;
  }

  return new Intl.DateTimeFormat("zh-CN", {
    month: "2-digit",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
  }).format(date);
}

function escapeHtml(value) {
  return String(value)
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#39;");
}

function resetForm() {
  state.editingId = null;
  elements.todoForm.reset();
  elements.priority.value = "medium";
  elements.source.value = "agent";
  elements.formTitle.textContent = "Create To Do";
  elements.formSubtitle.textContent = "创建新任务，供 Agent、人工或自动化流程消费。";
  elements.submitButton.textContent = "创建待办";
  elements.editingIndicator.hidden = true;
  elements.cancelEdit.hidden = true;
}

function beginEdit(id) {
  const todo = state.todos.find((item) => item.id === id);
  if (!todo) {
    showMessage("未找到要编辑的待办。", "error");
    return;
  }

  state.editingId = id;
  elements.title.value = todo.title;
  elements.description.value = todo.description || "";
  elements.priority.value = todo.priority;
  elements.source.value = todo.source;
  elements.tags.value = todo.tags.join(", ");
  elements.formTitle.textContent = "Edit To Do";
  elements.formSubtitle.textContent = "当前处于编辑模式，提交后会调用 PATCH 更新任务。";
  elements.submitButton.textContent = "保存修改";
  elements.editingIndicator.hidden = false;
  elements.cancelEdit.hidden = false;
  elements.title.focus();
}

function formPayload() {
  return {
    title: elements.title.value.trim(),
    description: elements.description.value.trim(),
    priority: elements.priority.value,
    source: elements.source.value,
    tags: elements.tags.value
      .split(",")
      .map((tag) => tag.trim())
      .filter(Boolean),
  };
}

async function loadHealth() {
  const health = await request("/health");
  elements.dataFile.textContent = health.data_file || "Unavailable";
  setHealth(true, "Ready");
}

async function loadStats() {
  const stats = await request("/stats");
  renderStats(stats);
}

async function loadTodos() {
  const items = await request(`/todos${buildTodoQuery()}`);
  renderTodos(items);
}

async function refreshAll({ preserveMessage = false } = {}) {
  try {
    await loadHealth();
    await Promise.all([loadStats(), loadTodos()]);
    if (!preserveMessage) {
      hideMessage();
    }
  } catch (error) {
    setHealth(false, "Offline");
    showMessage(`无法连接本地服务：${error.message}`, "error");
  }
}

async function submitTodo(event) {
  event.preventDefault();

  const payload = formPayload();
  if (!payload.title) {
    showMessage("标题不能为空。", "error");
    return;
  }

  try {
    if (state.editingId) {
      await request(`/todos/${state.editingId}`, {
        method: "PATCH",
        body: JSON.stringify({
          title: payload.title,
          description: payload.description,
          clear_description: !payload.description,
          priority: payload.priority,
          source: payload.source,
          replace_tags: payload.tags,
        }),
      });
      await refreshAll({ preserveMessage: true });
      showMessage("待办已更新。", "success");
    } else {
      await request("/todos", {
        method: "POST",
        body: JSON.stringify({
          title: payload.title,
          description: payload.description || null,
          priority: payload.priority,
          source: payload.source,
          tags: payload.tags,
        }),
      });
      await refreshAll({ preserveMessage: true });
      showMessage("待办已创建。", "success");
    }

    resetForm();
  } catch (error) {
    showMessage(`保存待办失败：${error.message}`, "error");
  }
}

async function updateStatus(id, status) {
  try {
    await request(`/todos/${id}`, {
      method: "PATCH",
      body: JSON.stringify({ status }),
    });
    await refreshAll({ preserveMessage: true });
    showMessage("状态已更新。", "success");
  } catch (error) {
    showMessage(`更新状态失败：${error.message}`, "error");
  }
}

async function deleteTodo(id) {
  try {
    await request(`/todos/${id}`, {
      method: "DELETE",
    });

    if (state.editingId === id) {
      resetForm();
    }

    await refreshAll({ preserveMessage: true });
    showMessage("待办已删除。", "success");
  } catch (error) {
    showMessage(`删除待办失败：${error.message}`, "error");
  }
}

async function seedDemoData() {
  try {
    const result = await request("/demo/seed", {
      method: "POST",
      body: JSON.stringify({ reset: false }),
    });
    await refreshAll({ preserveMessage: true });

    if (result.changed) {
      showMessage(`已注入 ${result.created} 条示例待办。`, "success");
    } else {
      showMessage("当前已有数据，示例数据未重复注入。", "info");
    }
  } catch (error) {
    showMessage(`注入示例数据失败：${error.message}`, "error");
  }
}

async function clearCompletedTodos() {
  try {
    const result = await request("/todos/completed", {
      method: "DELETE",
    });
    await refreshAll({ preserveMessage: true });
    showMessage(`已清理 ${result.deleted} 条已完成待办。`, "success");
  } catch (error) {
    showMessage(`清理已完成待办失败：${error.message}`, "error");
  }
}

elements.todoForm.addEventListener("submit", submitTodo);
elements.cancelEdit.addEventListener("click", resetForm);
elements.filtersForm.addEventListener("submit", async (event) => {
  event.preventDefault();
  await refreshAll({ preserveMessage: false });
});
elements.refresh.addEventListener("click", async () => {
  await refreshAll({ preserveMessage: false });
});
elements.seedDemo.addEventListener("click", seedDemoData);
elements.clearCompleted.addEventListener("click", clearCompletedTodos);
elements.todoList.addEventListener("click", (event) => {
  const button = event.target.closest("[data-action]");
  if (!button) {
    return;
  }

  const { action, id, statusTarget } = button.dataset;
  if (action === "edit") {
    beginEdit(id);
  } else if (action === "delete") {
    deleteTodo(id);
  } else if (action === "status") {
    updateStatus(id, statusTarget);
  }
});

resetForm();
await refreshAll();
