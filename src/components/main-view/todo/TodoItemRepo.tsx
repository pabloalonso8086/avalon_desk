/** Repo of a ToDo item, named as its terminal. User data: never translated. */
export function TodoItemRepo({ name }: { name: string }) {
  return (
    <span className="todo-item__repo" title={name}>
      {name}
    </span>
  );
}
