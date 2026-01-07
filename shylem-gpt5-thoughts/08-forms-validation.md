## Forms & Validation

### Goals
- Compose inputs with labels, help, errors
- Validation: sync + async; schema integration later (serde/valico/etc.)
- Submission lifecycle: pending, success, error, retry

### API Sketch

```rust
let form = Form::new()
  .field(TextInput::new().label("Username").bind(user.signal()))
  .field(PasswordInput::new().label("Password").bind(pass.signal()))
  .on_submit(|state| async move { /* login */ })
  .validate(|v| v.non_empty("Username").min_len("Password", 8));
```

Errors render near fields and in a summary; ARIA attributes applied.


