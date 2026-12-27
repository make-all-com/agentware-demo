interface TodoItem {
  id: string;
  title: string;
  description?: string;
  status: string;
  priority: string;
  source: string;
  tags: string[];
}

const BASE_URL = 'http://127.0.0.1:7331';

@Entry
@Component
struct Index {
  @State title: string = '';
  @State tags: string = '';
  @State description: string = '';
  @State message: string = 'Ready';
  @State todos: TodoItem[] = [];
  @State total: number = 0;
  @State openCount: number = 0;
  @State inProgressCount: number = 0;
  @State doneCount: number = 0;

  aboutToAppear(): void {
    this.refreshDashboard();
  }

  async refreshDashboard(): Promise<void> {
    try {
      const [statsResponse, todosResponse] = await Promise.all([
        fetch(`${BASE_URL}/stats`),
        fetch(`${BASE_URL}/todos`)
      ]);

      const statsJson = await statsResponse.json();
      const todosJson = await todosResponse.json();

      this.total = statsJson.data?.total ?? 0;
      this.openCount = statsJson.data?.open ?? 0;
      this.inProgressCount = statsJson.data?.in_progress ?? 0;
      this.doneCount = statsJson.data?.done ?? 0;
      this.todos = todosJson.data ?? [];
      this.message = 'Connected';
    } catch (error) {
      this.message = `Backend offline: ${JSON.stringify(error)}`;
    }
  }

  async createTodo(): Promise<void> {
    if (!this.title.trim()) {
      this.message = 'Please enter a title';
      return;
    }

    try {
      await fetch(`${BASE_URL}/todos`, {
        method: 'POST',
        headers: {
          'content-type': 'application/json'
        },
        body: JSON.stringify({
          title: this.title,
          description: this.description || null,
          priority: 'medium',
          source: 'agent',
          tags: this.tags
            .split(',')
            .map(tag => tag.trim())
            .filter(tag => !!tag)
        })
      });

      this.title = '';
      this.description = '';
      this.tags = '';
      await this.refreshDashboard();
      this.message = 'Created';
    } catch (error) {
      this.message = `Create failed: ${JSON.stringify(error)}`;
    }
  }

  async seedDemo(): Promise<void> {
    try {
      await fetch(`${BASE_URL}/demo/seed`, {
        method: 'POST',
        headers: {
          'content-type': 'application/json'
        },
        body: JSON.stringify({ reset: false })
      });
      await this.refreshDashboard();
      this.message = 'Demo data synced';
    } catch (error) {
      this.message = `Seed failed: ${JSON.stringify(error)}`;
    }
  }

  async clearCompleted(): Promise<void> {
    try {
      await fetch(`${BASE_URL}/todos/completed`, {
        method: 'DELETE'
      });
      await this.refreshDashboard();
      this.message = 'Completed todos removed';
    } catch (error) {
      this.message = `Clear failed: ${JSON.stringify(error)}`;
    }
  }

  async updateStatus(id: string, status: string): Promise<void> {
    try {
      await fetch(`${BASE_URL}/todos/${id}`, {
        method: 'PATCH',
        headers: {
          'content-type': 'application/json'
        },
        body: JSON.stringify({ status })
      });
      await this.refreshDashboard();
      this.message = 'Status updated';
    } catch (error) {
      this.message = `Update failed: ${JSON.stringify(error)}`;
    }
  }

  async deleteTodo(id: string): Promise<void> {
    try {
      await fetch(`${BASE_URL}/todos/${id}`, {
        method: 'DELETE'
      });
      await this.refreshDashboard();
      this.message = 'Todo deleted';
    } catch (error) {
      this.message = `Delete failed: ${JSON.stringify(error)}`;
    }
  }

  build() {
    Column({ space: 16 }) {
      Text('Agent To Do')
        .fontSize(32)
        .fontWeight(FontWeight.Bold)

      Text(`Base URL: ${BASE_URL}`)
        .fontSize(14)
        .fontColor('#8B6A32')

      Row({ space: 12 }) {
        Column({ space: 4 }) {
          Text('Total').fontSize(12).fontColor('#6F6A61')
          Text(`${this.total}`).fontSize(24).fontWeight(FontWeight.Bold)
        }
        .padding(12)
        .backgroundColor('#FFF8EB')
        .borderRadius(16)

        Column({ space: 4 }) {
          Text('Open').fontSize(12).fontColor('#6F6A61')
          Text(`${this.openCount}`).fontSize(24).fontWeight(FontWeight.Bold)
        }
        .padding(12)
        .backgroundColor('#FFF8EB')
        .borderRadius(16)

        Column({ space: 4 }) {
          Text('Doing').fontSize(12).fontColor('#6F6A61')
          Text(`${this.inProgressCount}`).fontSize(24).fontWeight(FontWeight.Bold)
        }
        .padding(12)
        .backgroundColor('#FFF8EB')
        .borderRadius(16)

        Column({ space: 4 }) {
          Text('Done').fontSize(12).fontColor('#6F6A61')
          Text(`${this.doneCount}`).fontSize(24).fontWeight(FontWeight.Bold)
        }
        .padding(12)
        .backgroundColor('#FFF8EB')
        .borderRadius(16)
      }

      TextInput({ text: this.title, placeholder: '待办标题' })
        .onChange(value => this.title = value)

      TextInput({ text: this.description, placeholder: '描述' })
        .onChange(value => this.description = value)

      TextInput({ text: this.tags, placeholder: '标签，逗号分隔' })
        .onChange(value => this.tags = value)

      Row({ space: 12 }) {
        Button('创建')
          .onClick(() => this.createTodo())
        Button('刷新')
          .onClick(() => this.refreshDashboard())
        Button('示例数据')
          .onClick(() => this.seedDemo())
        Button('清理完成')
          .onClick(() => this.clearCompleted())
      }

      Text(this.message)
        .fontSize(14)
        .fontColor('#6F6A61')

      List() {
        ForEach(this.todos, (todo: TodoItem) => {
          ListItem() {
            Column({ space: 10 }) {
              Text(todo.title)
                .fontSize(18)
                .fontWeight(FontWeight.Medium)

              if (todo.description) {
                Text(todo.description!)
                  .fontSize(14)
                  .fontColor('#6F6A61')
              }

              Text(`${todo.status} · ${todo.priority} · ${todo.source}`)
                .fontSize(13)
                .fontColor('#8B6A32')

              if (todo.tags.length > 0) {
                Text(`#${todo.tags.join('  #')}`)
                  .fontSize(12)
                  .fontColor('#6F6A61')
              }

              Row({ space: 10 }) {
                if (todo.status == 'open') {
                  Button('Start')
                    .onClick(() => this.updateStatus(todo.id, 'in_progress'))
                  Button('Done')
                    .onClick(() => this.updateStatus(todo.id, 'done'))
                } else if (todo.status == 'in_progress') {
                  Button('Done')
                    .onClick(() => this.updateStatus(todo.id, 'done'))
                  Button('Reopen')
                    .onClick(() => this.updateStatus(todo.id, 'open'))
                } else {
                  Button('Reopen')
                    .onClick(() => this.updateStatus(todo.id, 'open'))
                }

                Button('Delete')
                  .onClick(() => this.deleteTodo(todo.id))
              }
            }
            .alignItems(HorizontalAlign.Start)
            .padding(16)
            .backgroundColor('#FFF8EB')
            .borderRadius(18)
          }
        }, (todo: TodoItem) => todo.id)
      }
      .divider({ strokeWidth: 0 })
      .layoutWeight(1)
    }
    .padding(20)
    .backgroundColor('#F4EFE5')
    .width('100%')
    .height('100%')
  }
}
