use leptos::prelude::*;
use uuid::Uuid;
use crate::models::task::Task;

#[component]
pub fn TaskCard(
    task: Task,
    tasks: RwSignal<Vec<Task>>,
    selected_tasks: RwSignal<Vec<Uuid>>,
) -> impl IntoView {

    let task_id = task.id();
    let task_id_str = task_id.to_string();
    let task_title = task.title.clone();
    let task_for_delete = task.clone();

    let on_check_task = move |_| {
        if selected_tasks.with(|t| t.contains(&task_id)) {
            selected_tasks.update(|v| v.retain(|x| x != &task_id));
        } else {
            selected_tasks.update(|v| v.push(task_id));
        }
    };

    let on_delete_task = move |_| {
        tasks.update(|v| v.retain(|x| x != &task_for_delete));
    };

    view! {
        <div class="task-card">
            <button class="task-card-content" on:click=on_check_task>
                <input
                    type="checkbox"
                    id=task_id_str.clone()
                    class="checkbox"
                    checked=move || selected_tasks.with(|t| t.contains(&task_id))
                />
                <label for=task_id_str>{task_title}</label>
            </button>
            <button id="delete-btn" on:click=on_delete_task>
                <svg
                    xmlns="http://www.w3.org/2000/svg"
                    width="20"
                    height="20"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="2"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                >
                    <path d="M3 6h18"></path>
                    <path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"></path>
                    <path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"></path>
                    <line x1="10" x2="10" y1="11" y2="17"></line>
                    <line x1="14" x2="14" y1="11" y2="17"></line>
                </svg>
            </button>
        </div>
    }
}
