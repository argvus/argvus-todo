//! Projects, sections and tasks through the public `Store` API that both
//! interfaces use.

use argvus_todo_core::board::{self, BoardRow};
use argvus_todo_core::error::Entity;
use argvus_todo_core::search::Query;
use argvus_todo_core::validate::{Field, ValidationError};
use argvus_todo_core::{Direction, Error, ProjectId, SectionId, Store, TaskId};
use std::path::PathBuf;

struct Fixture {
  _directory: tempfile::TempDir,
  database: PathBuf,
}

fn fixture() -> Fixture {
  let directory = tempfile::tempdir().expect("temporary directory");
  let database = directory.path().join("data").join("argvus-todo.db");
  Fixture {
    _directory: directory,
    database,
  }
}

fn titles(store: &Store, project: ProjectId) -> Vec<String> {
  store
    .project_view(project)
    .expect("view")
    .sections
    .iter()
    .flat_map(|section| section.active.iter().map(|task| task.title.clone()))
    .collect()
}

#[test]
fn creates_renames_lists_and_deletes_projects() {
  let fixture = fixture();
  let mut store = Store::open(&fixture.database).expect("open");
  let argvus = store.create_project("  ARGVUS ").expect("project");
  let website = store.create_project("Website").expect("project");
  assert_eq!(argvus.name, "ARGVUS");
  assert_eq!((argvus.position, website.position), (0, 1));

  store
    .rename_project(website.id, "Website docs")
    .expect("rename");
  let projects = store.projects().expect("projects");
  let names: Vec<_> = projects
    .iter()
    .map(|summary| summary.project.name.as_str())
    .collect();
  assert_eq!(names, ["ARGVUS", "Website docs"]);

  store.delete_project(argvus.id).expect("delete");
  let projects = store.projects().expect("projects");
  assert_eq!(projects.len(), 1);
  assert_eq!(projects[0].project.position, 0, "positions close the gap");
}

#[test]
fn refuses_empty_names_and_unknown_records() {
  let fixture = fixture();
  let mut store = Store::open(&fixture.database).expect("open");
  assert!(matches!(
    store.create_project("   "),
    Err(Error::Invalid(ValidationError::Empty(Field::ProjectName)))
  ));
  assert!(matches!(
    store.rename_project(ProjectId::new(), "Name"),
    Err(Error::NotFound(Entity::Project))
  ));
  assert!(matches!(
    store.create_section(ProjectId::new(), "Development"),
    Err(Error::NotFound(Entity::Project))
  ));
  assert!(matches!(
    store.create_task(SectionId::new(), "Task", None),
    Err(Error::NotFound(Entity::Section))
  ));
  assert!(matches!(
    store.complete_task(TaskId::new()),
    Err(Error::NotFound(Entity::Task))
  ));
}

#[test]
fn creates_edits_and_orders_sections_and_tasks() {
  let fixture = fixture();
  let mut store = Store::open(&fixture.database).expect("open");
  let project = store.create_project("ARGVUS").expect("project");
  let development = store
    .create_section(project.id, "Development")
    .expect("section");
  let documentation = store
    .create_section(project.id, "Documentation")
    .expect("section");
  store
    .rename_section(documentation.id, "Docs")
    .expect("rename");

  let first = store
    .create_task(development.id, "Implement new interface", None)
    .expect("task");
  let second = store
    .create_task(
      development.id,
      "Fix configuration",
      Some("  in config.toml \n"),
    )
    .expect("task");
  assert_eq!(second.description.as_deref(), Some("in config.toml"));
  store
    .edit_task(first.id, "Implement the GTK interface", Some(""))
    .expect("edit");
  let edited = store.task(first.id).expect("task");
  assert_eq!(edited.title, "Implement the GTK interface");
  assert_eq!(edited.description, None, "an empty description is dropped");
  assert!(edited.updated_at >= edited.created_at);

  let view = store.project_view(project.id).expect("view");
  let section_names: Vec<_> = view
    .sections
    .iter()
    .map(|section| section.section.name.as_str())
    .collect();
  assert_eq!(section_names, ["Development", "Docs"]);
  assert_eq!(
    titles(&store, project.id),
    ["Implement the GTK interface", "Fix configuration"]
  );

  assert!(
    store
      .move_section(documentation.id, Direction::Up)
      .expect("move")
  );
  assert!(
    !store
      .move_section(documentation.id, Direction::Up)
      .expect("move"),
    "already first"
  );
  let sections = store.sections(project.id).expect("sections");
  assert_eq!(sections[0].id, documentation.id);
}

#[test]
fn reorders_pending_tasks_around_completed_ones() {
  let fixture = fixture();
  let mut store = Store::open(&fixture.database).expect("open");
  let project = store.create_project("ARGVUS").expect("project");
  let section = store
    .create_section(project.id, "Development")
    .expect("section");
  let first = store.create_task(section.id, "first", None).expect("task");
  let middle = store.create_task(section.id, "middle", None).expect("task");
  let last = store.create_task(section.id, "last", None).expect("task");

  store.complete_task(middle.id).expect("complete");
  assert!(store.move_task(last.id, Direction::Up).expect("move"));
  assert_eq!(titles(&store, project.id), ["last", "first"]);
  assert!(
    !store.move_task(middle.id, Direction::Down).expect("move"),
    "completed tasks stay put"
  );
  assert!(
    !store.move_task(last.id, Direction::Up).expect("move"),
    "already first"
  );

  store.restore_task(middle.id).expect("restore");
  assert_eq!(
    titles(&store, project.id),
    ["last", "middle", "first"],
    "a restored task returns to its own position"
  );

  store.delete_task(first.id).expect("delete");
  let positions: Vec<_> = store
    .section_tasks(section.id)
    .expect("tasks")
    .iter()
    .map(|task| task.position)
    .collect();
  assert_eq!(positions, [0, 1]);
}

#[test]
fn completion_is_reversible_and_never_deletes() {
  let fixture = fixture();
  let mut store = Store::open(&fixture.database).expect("open");
  let project = store.create_project("ARGVUS").expect("project");
  let section = store
    .create_section(project.id, "Development")
    .expect("section");
  let task = store
    .create_task(section.id, "Organize crates", None)
    .expect("task");

  assert!(store.toggle_task(task.id).expect("toggle"));
  let completed = store.task(task.id).expect("task");
  assert!(completed.is_completed());
  let completed_at = completed.completed_at.expect("completion time");
  // Completing again keeps the first completion time.
  store.complete_task(task.id).expect("complete again");
  assert_eq!(
    store.task(task.id).expect("task").completed_at,
    Some(completed_at)
  );

  let view = store.project_view(project.id).expect("view");
  assert!(view.sections[0].active.is_empty());
  assert_eq!(view.sections[0].completed.len(), 1);
  let counts = view.counts();
  assert_eq!(
    (counts.pending, counts.completed, counts.total()),
    (0, 1, 1)
  );

  assert!(!store.toggle_task(task.id).expect("toggle"));
  let restored = store.task(task.id).expect("task");
  assert_eq!(restored.completed_at, None);
  assert_eq!(store.totals().expect("totals").pending, 1);
}

#[test]
fn completed_tasks_list_the_most_recent_first() {
  let fixture = fixture();
  let mut store = Store::open(&fixture.database).expect("open");
  let project = store.create_project("ARGVUS").expect("project");
  let section = store
    .create_section(project.id, "Development")
    .expect("section");
  let older = store.create_task(section.id, "older", None).expect("task");
  let newer = store.create_task(section.id, "newer", None).expect("task");
  store.complete_task(older.id).expect("complete");
  std::thread::sleep(std::time::Duration::from_millis(5));
  store.complete_task(newer.id).expect("complete");
  let view = store.project_view(project.id).expect("view");
  let completed: Vec<_> = view.sections[0]
    .completed
    .iter()
    .map(|task| task.title.as_str())
    .collect();
  assert_eq!(completed, ["newer", "older"]);
}

#[test]
fn deleting_a_parent_deletes_its_children() {
  let fixture = fixture();
  let mut store = Store::open(&fixture.database).expect("open");
  let project = store.create_project("ARGVUS").expect("project");
  let kept = store.create_project("Website").expect("project");
  let development = store
    .create_section(project.id, "Development")
    .expect("section");
  let design = store.create_section(project.id, "Design").expect("section");
  let kept_section = store.create_section(kept.id, "Docs").expect("section");
  store
    .create_task(development.id, "one", None)
    .expect("task");
  let two = store
    .create_task(development.id, "two", None)
    .expect("task");
  store.complete_task(two.id).expect("complete");
  store.create_task(design.id, "three", None).expect("task");
  store
    .create_task(kept_section.id, "kept", None)
    .expect("task");

  let impact = store.project_deletion(project.id).expect("impact");
  assert_eq!((impact.sections, impact.tasks), (2, 3));
  assert_eq!(
    store
      .section_deletion(development.id)
      .expect("impact")
      .tasks,
    2
  );

  store
    .delete_section(development.id)
    .expect("delete section");
  assert!(matches!(
    store.task(two.id),
    Err(Error::NotFound(Entity::Task))
  ));
  assert_eq!(store.sections(project.id).expect("sections")[0].position, 0);

  store.delete_project(project.id).expect("delete project");
  assert_eq!(
    store.totals().expect("totals").total(),
    1,
    "only the other project's task is left"
  );
  assert!(matches!(
    store.section(design.id),
    Err(Error::NotFound(Entity::Section))
  ));
}

#[test]
fn the_database_enforces_references_and_rules() {
  let fixture = fixture();
  Store::open(&fixture.database).expect("create");
  let connection = rusqlite::Connection::open(&fixture.database).expect("raw connection");
  connection
    .pragma_update(None, "foreign_keys", true)
    .expect("foreign keys");
  let orphan = connection.execute(
    "INSERT INTO sections (id, project_id, name, position, created_at, updated_at)
     VALUES ('s', 'missing', 'Orphan', 0, 'now', 'now')",
    [],
  );
  assert!(orphan.is_err(), "a section needs an existing project");
  let blank = connection.execute(
    "INSERT INTO projects (id, name, position, created_at, updated_at)
     VALUES ('p', '   ', 0, 'now', 'now')",
    [],
  );
  assert!(blank.is_err(), "a project needs a name");
}

#[test]
fn data_survives_a_restart() {
  let fixture = fixture();
  let project_id = {
    let mut store = Store::open(&fixture.database).expect("open");
    let project = store.create_project("Personal").expect("project");
    let section = store.create_section(project.id, "Home").expect("section");
    let task = store
      .create_task(section.id, "Water plants", Some("Twice a week"))
      .expect("task");
    store.complete_task(task.id).expect("complete");
    project.id
  };
  let store = Store::open(&fixture.database).expect("reopen");
  let view = store.project_view(project_id).expect("view");
  assert_eq!(view.project.name, "Personal");
  let task = &view.sections[0].completed[0];
  assert_eq!(task.title, "Water plants");
  assert_eq!(task.description.as_deref(), Some("Twice a week"));
  assert!(task.is_completed());
}

#[test]
fn each_connection_sees_the_other_ones_changes() {
  let fixture = fixture();
  let mut gtk = Store::open(&fixture.database).expect("first interface");
  let terminal = Store::open(&fixture.database).expect("second interface");
  assert!(!terminal.has_changed().expect("poll"));

  let project = gtk.create_project("Shared").expect("project");
  assert!(
    terminal.has_changed().expect("poll"),
    "a commit elsewhere is noticed"
  );
  assert!(!terminal.has_changed().expect("poll"), "and reported once");
  assert_eq!(
    terminal.project(project.id).expect("project").name,
    "Shared"
  );
  assert!(
    !gtk.has_changed().expect("poll"),
    "own writes are not reported"
  );
}

#[test]
fn destinations_list_every_section_with_its_project() {
  let fixture = fixture();
  let mut store = Store::open(&fixture.database).expect("open");
  let argvus = store.create_project("ARGVUS").expect("project");
  let website = store.create_project("Website").expect("project");
  store
    .create_section(website.id, "Development")
    .expect("section");
  store.create_section(argvus.id, "Design").expect("section");
  let destinations: Vec<_> = store
    .destinations()
    .expect("destinations")
    .into_iter()
    .map(|destination| {
      format!(
        "{} › {}",
        destination.project_name, destination.section.name
      )
    })
    .collect();
  assert_eq!(destinations, ["ARGVUS › Design", "Website › Development"]);
}

#[test]
fn the_database_file_is_private() {
  use std::os::unix::fs::PermissionsExt;
  let fixture = fixture();
  Store::open(&fixture.database).expect("open");
  let mode = std::fs::metadata(&fixture.database)
    .expect("metadata")
    .permissions()
    .mode();
  assert_eq!(mode & 0o777, 0o600);
}

#[test]
fn refuses_a_file_that_is_not_a_database() {
  let fixture = fixture();
  std::fs::create_dir_all(fixture.database.parent().expect("parent")).expect("directory");
  std::fs::write(
    &fixture.database,
    "this is not SQLite, just some text that is long enough",
  )
  .expect("write");
  assert!(matches!(
    Store::open(&fixture.database),
    Err(Error::Corrupted { .. })
  ));
}

#[test]
fn collapsing_hides_the_tasks_of_a_section_and_is_shared() {
  let fixture = fixture();
  let mut gtk = Store::open(&fixture.database).expect("first interface");
  let terminal = Store::open(&fixture.database).expect("second interface");
  let project = gtk.create_project("ARGVUS").expect("project");
  let development = gtk
    .create_section(project.id, "Development")
    .expect("section");
  let documentation = gtk
    .create_section(project.id, "Documentation")
    .expect("section");
  let task = gtk
    .create_task(development.id, "Build", None)
    .expect("task");
  assert!(!gtk.section(development.id).expect("section").collapsed);
  terminal.has_changed().expect("poll");

  let before = gtk.section(development.id).expect("section").updated_at;
  gtk
    .set_section_collapsed(development.id, true)
    .expect("collapse");
  let section = terminal.section(development.id).expect("section");
  assert!(section.collapsed, "saved for every interface");
  assert_eq!(section.updated_at, before, "display state is not an edit");
  assert!(
    terminal.has_changed().expect("poll"),
    "the other interface reloads"
  );

  let view = gtk.project_view(project.id).expect("view");
  let rows = board::rows(&view, |_| true);
  assert_eq!(
    rows
      .iter()
      .filter(|row| row.section() == Some(development.id))
      .count(),
    1,
    "only the header: {rows:?}"
  );
  assert!(!rows.contains(&BoardRow::Task(task.id)));
  assert!(rows.contains(&BoardRow::AddTask(documentation.id)));
  assert!(!board::all_collapsed(&view));
  assert!(
    board::collapse_all_target(&view),
    "one is open: collapse all"
  );

  gtk
    .set_sections_collapsed(project.id, true)
    .expect("collapse all");
  let view = gtk.project_view(project.id).expect("view");
  assert!(board::all_collapsed(&view));
  assert!(!board::collapse_all_target(&view), "all closed: expand all");
  assert_eq!(
    board::rows(&view, |_| true),
    [
      BoardRow::Section(development.id),
      BoardRow::Section(documentation.id),
      BoardRow::AddSection
    ]
  );

  gtk
    .set_sections_collapsed(project.id, false)
    .expect("expand all");
  assert!(
    board::rows(&gtk.project_view(project.id).expect("view"), |_| true)
      .contains(&BoardRow::Task(task.id))
  );
  drop(gtk);
  let reopened = Store::open(&fixture.database).expect("reopen");
  assert!(!reopened.section(development.id).expect("section").collapsed);
}

#[test]
fn collapsing_refuses_unknown_records() {
  let fixture = fixture();
  let mut store = Store::open(&fixture.database).expect("open");
  assert!(matches!(
    store.set_section_collapsed(SectionId::new(), true),
    Err(Error::NotFound(Entity::Section))
  ));
  assert!(matches!(
    store.set_sections_collapsed(ProjectId::new(), true),
    Err(Error::NotFound(Entity::Project))
  ));
}

/// The names and titles of what `text` finds, in the order of the board.
fn found(store: &Store, project: ProjectId, text: &str) -> Vec<String> {
  let view = store.project_view(project).expect("view");
  board::search_rows(&view, &Query::new(text))
    .into_iter()
    .map(|row| match row {
      BoardRow::Section(id) => view.section(id).expect("section").section.name.clone(),
      BoardRow::Task(id) => view.task(id).expect("task").title.clone(),
      BoardRow::CompletedTask(id) => format!("✓ {}", view.task(id).expect("task").title),
      BoardRow::Completed(_) => "Completed".to_owned(),
      other => panic!("{other:?} is not a search result"),
    })
    .collect()
}

#[test]
fn a_search_finds_sections_and_tasks_by_their_words() {
  let fixture = fixture();
  let mut store = Store::open(&fixture.database).expect("open");
  let project = store.create_project("Casa").expect("project").id;
  let shopping = store
    .create_section(project, "Compras")
    .expect("section")
    .id;
  let repairs = store
    .create_section(project, "Manutenção")
    .expect("section")
    .id;
  store.create_section(project, "Vazia").expect("section");
  store.create_task(shopping, "Leite", None).expect("task");
  let bread = store
    .create_task(shopping, "Pão francês", None)
    .expect("task")
    .id;
  store
    .create_task(repairs, "Torneira", Some("Vedação\nda cozinha"))
    .expect("task");
  store.complete_task(bread).expect("complete");
  // Collapsed sections are searched too.
  store
    .set_sections_collapsed(project, true)
    .expect("collapse");

  assert_eq!(found(&store, project, "LEI"), ["Compras", "Leite"]);
  assert_eq!(
    found(&store, project, "pao frances"),
    ["Compras", "Completed", "✓ Pão francês"]
  );
  assert_eq!(
    found(&store, project, "compras"),
    ["Compras", "Leite", "Completed", "✓ Pão francês"],
    "a section found by its name keeps its tasks"
  );
  assert_eq!(
    found(&store, project, "leite compras"),
    ["Compras", "Leite"],
    "words of the section and of the task, in any order"
  );
  assert_eq!(
    found(&store, project, "cozinha"),
    ["Manutenção", "Torneira"]
  );
  assert_eq!(found(&store, project, "vaz"), ["Vazia"]);
  assert!(found(&store, project, "leite torneira").is_empty());
}

#[test]
fn a_search_moves_the_cursor_to_what_it_found_and_back() {
  let fixture = fixture();
  let mut store = Store::open(&fixture.database).expect("open");
  let project = store.create_project("Home").expect("project").id;
  let section = store
    .create_section(project, "Shopping")
    .expect("section")
    .id;
  let milk = store.create_task(section, "Milk", None).expect("task").id;
  let bread = store.create_task(section, "Bread", None).expect("task").id;
  store.complete_task(bread).expect("complete");
  let view = store.project_view(project).expect("view");
  let first = |text: &str| {
    let query = Query::new(text);
    board::first_match(&view, &board::search_rows(&view, &query), &query)
  };
  assert_eq!(first("shop"), Some(BoardRow::Section(section)));
  assert_eq!(first("milk"), Some(BoardRow::Task(milk)));
  assert_eq!(first("bread"), Some(BoardRow::CompletedTask(bread)));
  assert_eq!(first("nothing"), None);

  let rows = board::rows(&view, |_| false);
  let shown = |rows: &[BoardRow], row| board::visible_or_parent(&view, rows, row);
  assert_eq!(
    shown(&rows, BoardRow::Task(milk)),
    Some(BoardRow::Task(milk))
  );
  assert_eq!(
    shown(&rows, BoardRow::CompletedTask(bread)),
    Some(BoardRow::Completed(section))
  );
  let collapsed = [BoardRow::Section(section), BoardRow::AddSection];
  for row in [BoardRow::Task(milk), BoardRow::CompletedTask(bread)] {
    assert_eq!(shown(&collapsed, row), Some(BoardRow::Section(section)));
  }
}
