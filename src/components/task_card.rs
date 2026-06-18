use leptos::prelude::*;

#[component]
pub fn TaskCard(
    task: String,
    tasks: RwSignal<Vec<String>>,
    selected_tasks: RwSignal<Vec<String>>,
) -> impl IntoView {
    let task_for_click = task.clone();
    let task_for_delete = task.clone();
    let task_for_checked = task.clone();
    let task_for_id = task.clone();
    let task_for_label = task.clone();
    let task_for_text = task.clone();

    let on_check_task = move |target: RwSignal<Vec<String>>, value: String| {
        if target.get().contains(&value) {
            target.update(|v| v.retain(|x| x != &value));
        } else {
            target.update(|v| v.push(value));
        }
    };

    let on_delete_task = move |target: RwSignal<Vec<String>>, value: String| {
        target.update(|v| v.retain(|x| x != &value));
    };

    view! {
        <div class="task-card">
            <button
                class="task-card-content"
                on:click=move |_| on_check_task(selected_tasks, task_for_click.clone())
            >
                <input
                    type="checkbox"
                    id=task_for_id
                    class="checkbox"
                    checked=move || selected_tasks.with(|t| t.contains(&task_for_checked))
                />
                <label for=task_for_label>{task_for_text}</label>
            </button>
            <button
                id="delete-btn"
                on:click=move |_| on_delete_task(tasks, task_for_delete.clone())
            >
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
