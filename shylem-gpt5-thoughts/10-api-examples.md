## API Examples

### Button

```rust
Button::new(ButtonProps {
  label: "Save".into(),
  on_click: Some(Box::new(|state: &mut AppState| state.save())),
  disabled: false,
  variant: ButtonVariant::Solid,
  size: ControlSize::Md,
}).view()
```

### Layout

```rust
Stack::row()
  .gap(12)
  .push(Stat::tile("Tasks", "24").tone(Tone::Info))
  .push(Stat::tile("Accuracy", "92%"))
```

### Theming

```rust
ThemeProvider::with(Theme::dark(), app())
```

### Router

```rust
AppShell::new()
  .content(router.render())
  .footer(BottomNav::new())
```


