/**
 * @typedef {"open" | "in_progress" | "done"} TodoStatus
 * @typedef {"low" | "medium" | "high" | "critical"} TodoPriority
 * @typedef {"human" | "agent" | "automation"} TodoSource
 *
 * @typedef {{
 *   id: string,
 *   title: string,
 *   description?: string | null,
 *   status: TodoStatus,
 *   priority: TodoPriority,
 *   source: TodoSource,
 *   tags: string[],
 *   created_at: string,
 *   updated_at: string,
 *   completed_at?: string | null
 * }} TodoItem
 *
 * @typedef {{
 *   human: number,
 *   agent: number,
 *   automation: number
 * }} TodoSourceBreakdown
 *
 * @typedef {{
 *   tag: string,
 *   count: number
 * }} TodoTagBreakdown
 *
 * @typedef {{
 *   total: number,
 *   open: number,
 *   in_progress: number,
 *   done: number,
 *   high_priority: number,
 *   critical_priority: number,
 *   by_source: TodoSourceBreakdown,
 *   top_tags: TodoTagBreakdown[]
 * }} TodoStats
 *
 * @typedef {{
 *   service: string,
 *   version: string,
 *   data_file: string
 * }} HealthResponse
 *
 * @typedef {{
 *   status?: TodoStatus,
 *   tag?: string,
 *   search?: string,
 *   source?: TodoSource
 * }} TodoListOptions
 *
 * @typedef {{
 *   title: string,
 *   description?: string | null,
 *   priority?: TodoPriority,
 *   tags?: string[],
 *   source?: TodoSource
 * }} NewTodoRequest
 *
 * @typedef {{
 *   title?: string,
 *   description?: string,
 *   clear_description?: boolean,
 *   status?: TodoStatus,
 *   priority?: TodoPriority,
 *   source?: TodoSource,
 *   append_tags?: string[],
 *   replace_tags?: string[]
 * }} UpdateTodoRequest
 *
 * @typedef {{ deleted: boolean, id: string }} DeleteTodoResponse
 * @typedef {{ deleted: number }} ClearCompletedResponse
 * @typedef {{ changed: boolean, created: number, todos: TodoItem[] }} SeedDemoResponse
 */

/**
 * Minimal reference client for the local Agentodo API.
 */
export class AgentodoClient {
  /**
   * @param {string} [baseUrl]
   * @param {typeof fetch} [fetchImpl]
   */
  constructor(baseUrl = "http://127.0.0.1:7331", fetchImpl = globalThis.fetch) {
    if (typeof fetchImpl !== "function") {
      throw new Error("A fetch implementation is required.");
    }

    this.baseUrl = normalizeBaseUrl(baseUrl);
    this.fetch = fetchImpl;
  }

  /** @returns {Promise<HealthResponse>} */
  health() {
    return this.#request("/health");
  }

  /** @returns {Promise<TodoStats>} */
  stats() {
    return this.#request("/stats");
  }

  /**
   * @param {TodoListOptions} [options]
   * @returns {Promise<TodoItem[]>}
   */
  listTodos(options = {}) {
    const search = new URLSearchParams();

    if (options.status) {
      search.set("status", options.status);
    }
    if (options.tag) {
      search.set("tag", options.tag);
    }
    if (options.search) {
      search.set("search", options.search);
    }
    if (options.source) {
      search.set("source", options.source);
    }

    const suffix = search.size > 0 ? `?${search.toString()}` : "";
    return this.#request(`/todos${suffix}`);
  }

  /**
   * @param {string} id
   * @returns {Promise<TodoItem>}
   */
  getTodo(id) {
    return this.#request(`/todos/${encodeURIComponent(id)}`);
  }

  /**
   * @param {NewTodoRequest} payload
   * @returns {Promise<TodoItem>}
   */
  createTodo(payload) {
    return this.#request("/todos", {
      method: "POST",
      body: payload,
    });
  }

  /**
   * @param {string} id
   * @param {UpdateTodoRequest} payload
   * @returns {Promise<TodoItem>}
   */
  updateTodo(id, payload) {
    return this.#request(`/todos/${encodeURIComponent(id)}`, {
      method: "PATCH",
      body: payload,
    });
  }

  /**
   * @param {string} id
   * @returns {Promise<DeleteTodoResponse>}
   */
  deleteTodo(id) {
    return this.#request(`/todos/${encodeURIComponent(id)}`, {
      method: "DELETE",
    });
  }

  /**
   * @param {{ reset?: boolean }} [options]
   * @returns {Promise<SeedDemoResponse>}
   */
  seedDemo(options = {}) {
    return this.#request("/demo/seed", {
      method: "POST",
      body: {
        reset: options.reset ?? false,
      },
    });
  }

  /** @returns {Promise<ClearCompletedResponse>} */
  clearCompleted() {
    return this.#request("/todos/completed", {
      method: "DELETE",
    });
  }

  /**
   * @param {string} path
   * @param {{ method?: string, body?: unknown }} [options]
   * @returns {Promise<any>}
   */
  async #request(path, options = {}) {
    const response = await this.fetch(`${this.baseUrl}${path}`, {
      method: options.method ?? "GET",
      headers: options.body ? { "Content-Type": "application/json" } : undefined,
      body: options.body ? JSON.stringify(options.body) : undefined,
    });

    const payload = await response.text();
    const data = payload ? JSON.parse(payload) : null;

    if (!response.ok) {
      const message = (data?.error?.message ?? payload) || `HTTP ${response.status}`;
      throw new Error(message);
    }

    return data?.data;
  }
}

/**
 * @param {string} baseUrl
 * @returns {string}
 */
function normalizeBaseUrl(baseUrl) {
  const trimmed = String(baseUrl).trim().replace(/\/+$/, "");
  if (!trimmed) {
    throw new Error("baseUrl is required");
  }
  return trimmed;
}

/**
 * @param {string} baseUrl
 * @param {typeof fetch} [fetchImpl]
 */
export function createAgentodoClient(baseUrl, fetchImpl) {
  return new AgentodoClient(baseUrl, fetchImpl);
}
