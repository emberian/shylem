# Subagent E: Forms & Validation System for Shylem

**Author**: Subagent E - Forms & Validation Specialist  
**Date**: 2025-08-12  
**Status**: Design Specification  

## Executive Summary

This report presents a comprehensive analysis of modern form libraries and validation patterns, culminating in the design of a type-safe, accessible, and cross-platform forms system for Shylem. The proposed system leverages Rust's type system to provide compile-time validation guarantees while maintaining excellent runtime performance and developer experience.

## Table of Contents

1. [Comparison of Form Library Approaches](#comparison-of-form-library-approaches)
2. [Proposed Form API with Validation DSL](#proposed-form-api-with-validation-dsl)
3. [Async Validation and Submission Patterns](#async-validation-and-submission-patterns)
4. [Error Handling and Display Strategies](#error-handling-and-display-strategies)
5. [Accessibility Implementation Guide](#accessibility-implementation-guide)
6. [Code Examples for Common Form Patterns](#code-examples-for-common-form-patterns)
7. [Implementation Roadmap](#implementation-roadmap)

---

## 1. Comparison of Form Library Approaches

### 1.1 Modern Web Form Libraries Analysis

#### React Hook Form (Winner in Performance & DX)

**Strengths:**
- **Uncontrolled components** - Minimal re-renders (4x fewer than Formik)
- **No dependencies** - 27.9kB bundle size vs Formik's 44.7kB
- **Built-in HTML5 validation** - Leverages native browser validation
- **Schema integration** - Works seamlessly with Yup, Zod, Joi
- **Active maintenance** - 4.9M weekly downloads (2024)

**Key Patterns:**
```javascript
// React Hook Form validation approach
const { register, handleSubmit, formState: { errors } } = useForm({
  mode: 'onSubmit', // validate on submit
  reValidateMode: 'onChange', // re-validate on change after first submit
  resolver: zodResolver(schema) // schema-based validation
});

// Field registration with validation rules
<input {...register('username', { 
  required: 'Username is required',
  minLength: { value: 3, message: 'Minimum 3 characters' }
})} />
```

#### Formik (Legacy but Feature-Rich)

**Weaknesses in 2024:**
- **Maintenance concerns** - Last commit 1+ year ago
- **Performance issues** - Controlled components cause excessive re-renders
- **Larger bundle** - More dependencies and larger size
- **2.5M weekly downloads** - Declining adoption

**Still useful patterns:**
- Declarative validation with `validationSchema`
- Built-in field-level and form-level validation
- Comprehensive form state management

#### SolidJS Forms (Modern Reactive Approach)

**Key Insights:**
- **Fine-grained reactivity** - Updates only affected components
- **No virtual DOM** - Direct DOM manipulation for performance
- **Signal-based** - Similar to Shylem's reactive architecture

### 1.2 Leptos Form Handling Patterns

**Server Function Integration:**
```rust
#[server]
pub async fn submit_user_form(
    username: String, 
    email: String
) -> Result<(), ServerFnError> {
    // Server-side validation and processing
    validate_username(&username)?;
    validate_email(&email)?;
    save_user(username, email).await?;
    Ok(())
}
```

**ActionForm with Progressive Enhancement:**
```rust
let submit_action = ServerAction::<SubmitUserForm>::new();

view! {
    <ActionForm action=submit_action>
        <input type="text" name="username" required />
        <input type="email" name="email" required />
        <button type="submit">Submit</button>
    </ActionForm>
}
```

**Key Strengths:**
- **Progressive enhancement** - Works without JavaScript
- **Type safety** - Compile-time validation of server functions
- **Unified validation** - Same validation logic on client and server

### 1.3 Validation Library Patterns

#### Zod (TypeScript-first Schema Validation)

**Core Patterns:**
```typescript
const UserSchema = z.object({
  username: z.string().min(3, "Minimum 3 characters"),
  email: z.string().email("Invalid email format"),
  age: z.number().int().min(18, "Must be 18 or older")
});

type User = z.infer<typeof UserSchema>; // Type inference
const result = UserSchema.safeParse(data); // Safe parsing with Result type
```

**Key Insights:**
- **Schema-first approach** - Define validation rules, get TypeScript types
- **Composable validators** - Chain validation methods fluently
- **Transform patterns** - Parse and transform data in one step

#### Rust Validation Libraries (validator, garde)

**Current Landscape:**
```rust
// validator crate approach
#[derive(Validate)]
struct User {
    #[validate(length(min = 3, message = "Username too short"))]
    username: String,
    #[validate(email)]
    email: String,
}
```

**Limitations:**
- **Proc macro heavy** - Compile-time overhead
- **Limited composability** - Hard to create reusable validation chains
- **No DSL** - Not as ergonomic as Zod-style APIs

---

## 2. Proposed Form API with Validation DSL

### 2.1 Core Design Principles

1. **Type Safety First** - Compile-time validation guarantees
2. **Zero-Cost Abstractions** - No runtime overhead for validation rules
3. **Composable Validation** - Reusable validation chains
4. **Cross-Platform** - Works on web, native, and server
5. **Accessibility by Default** - ARIA attributes automatically applied
6. **Progressive Enhancement** - Degrades gracefully without JavaScript

### 2.2 Validation DSL Design

```rust
// Schema definition with fluent API
pub struct UserFormSchema {
    pub username: Field<String>,
    pub email: Field<String>,
    pub age: Field<u32>,
    pub terms_accepted: Field<bool>,
}

impl FormSchema for UserFormSchema {
    fn define() -> Self {
        Self {
            username: Field::new("username")
                .required("Username is required")
                .min_length(3, "Must be at least 3 characters")
                .max_length(50, "Must be less than 50 characters")
                .pattern(r"^[a-zA-Z0-9_]+$", "Only letters, numbers, and underscores allowed"),
                
            email: Field::new("email")
                .required("Email is required")
                .email("Please enter a valid email address")
                .async_validator(check_email_availability),
                
            age: Field::new("age")
                .required("Age is required")
                .min_value(18, "Must be 18 or older")
                .max_value(120, "Please enter a realistic age"),
                
            terms_accepted: Field::new("terms_accepted")
                .required("You must accept the terms and conditions")
                .must_be_true("Terms must be accepted"),
        }
    }
}
```

### 2.3 Form Builder API

```rust
pub struct Form<T: FormSchema> {
    schema: T,
    state: FormState<T>,
    config: FormConfig,
}

impl<T: FormSchema> Form<T> {
    pub fn new() -> FormBuilder<T> {
        FormBuilder::new()
    }
    
    pub fn field<F>(&mut self, field: &Field<F>) -> FieldBuilder<F> 
    where F: FormValue {
        FieldBuilder::new(field, &mut self.state)
    }
    
    pub fn validate(&self) -> ValidationResult<T> {
        self.schema.validate(&self.state)
    }
    
    pub fn submit<A>(&self) -> SubmitAction<A> 
    where A: Action<Input = T::Output> {
        SubmitAction::new(self.validate())
    }
}

// Usage example
let mut form = Form::<UserFormSchema>::new()
    .mode(ValidationMode::OnSubmit)
    .re_validate_mode(ValidationMode::OnChange)
    .accessibility(AccessibilityConfig::full())
    .build();

let username_field = form.field(&form.schema.username)
    .label("Username")
    .placeholder("Enter your username")
    .help_text("Choose a unique username")
    .build();

let email_field = form.field(&form.schema.email)
    .label("Email Address")
    .input_type(InputType::Email)
    .build();

let submit_button = form.submit_button()
    .text("Create Account")
    .loading_text("Creating account...")
    .disabled_when(|state| !state.is_valid())
    .build();
```

### 2.4 Cross-Platform Component Integration

```rust
// Extend existing AppComponents trait
pub trait FormComponents: AppComponents {
    // Form container
    fn form<T: FormSchema>(
        form: &Form<T>,
        on_submit: impl Fn(&mut AppState, T::Output) + Send + Sync + 'static,
        children: Vec<Self::Output>
    ) -> Self::Output;
    
    // Input components
    fn text_input<T>(
        field: &FieldBuilder<T>,
        value: T,
        on_change: impl Fn(&mut AppState, T) + Send + Sync + 'static
    ) -> Self::Output where T: FormValue;
    
    fn email_input(/* similar signature */) -> Self::Output;
    fn password_input(/* similar signature */) -> Self::Output;
    fn number_input(/* similar signature */) -> Self::Output;
    fn checkbox_input(/* similar signature */) -> Self::Output;
    fn radio_group(/* similar signature */) -> Self::Output;
    fn select_input(/* similar signature */) -> Self::Output;
    fn textarea_input(/* similar signature */) -> Self::Output;
    
    // Validation display
    fn field_errors(errors: &[ValidationError]) -> Self::Output;
    fn form_summary(errors: &FormErrors) -> Self::Output;
    
    // Submit controls
    fn submit_button(
        text: &str,
        state: SubmitState,
        on_click: impl Fn(&mut AppState) + Send + Sync + 'static
    ) -> Self::Output;
}
```

---

## 3. Async Validation and Submission Patterns

### 3.1 Async Validation Architecture

```rust
pub enum ValidationTiming {
    OnSubmit,           // Validate only when form is submitted
    OnChange,           // Validate on every field change
    OnBlur,            // Validate when field loses focus
    OnChangeDebounced(Duration), // Validate after debounce period
}

pub trait AsyncValidator<T> {
    type Error: Display;
    
    async fn validate(&self, value: T) -> Result<(), Self::Error>;
}

// Example async validator
pub struct EmailAvailabilityValidator {
    api_client: ApiClient,
    debounce: Duration,
}

impl AsyncValidator<String> for EmailAvailabilityValidator {
    type Error = ValidationError;
    
    async fn validate(&self, email: String) -> Result<(), ValidationError> {
        tokio::time::sleep(self.debounce).await;
        
        let response = self.api_client
            .check_email_availability(&email)
            .await?;
            
        if response.available {
            Ok(())
        } else {
            Err(ValidationError::new("Email is already taken"))
        }
    }
}
```

### 3.2 Action<T> Integration Pattern

```rust
pub struct SubmitAction<T> {
    input: T,
    state: Arc<Mutex<SubmitState>>,
    retry_count: usize,
    max_retries: usize,
}

impl<T> SubmitAction<T> {
    pub async fn execute<A>(&self, action: A) -> SubmitResult<A::Output>
    where A: Action<Input = T> {
        let mut state_guard = self.state.lock().await;
        *state_guard = SubmitState::Submitting;
        drop(state_guard);
        
        let result = action.execute(self.input.clone()).await;
        
        let mut state_guard = self.state.lock().await;
        match result {
            Ok(output) => {
                *state_guard = SubmitState::Success(output.clone());
                Ok(output)
            },
            Err(error) if self.retry_count < self.max_retries => {
                *state_guard = SubmitState::Error(error.clone());
                self.retry().await
            },
            Err(error) => {
                *state_guard = SubmitState::Failed(error.clone());
                Err(error)
            }
        }
    }
}

#[derive(Clone, Debug)]
pub enum SubmitState {
    Idle,
    Validating,
    Submitting,
    Success(Value),
    Error(ActionError),
    Failed(ActionError),
}
```

### 3.3 Optimistic Updates Pattern

```rust
pub struct OptimisticFormSubmit<T, U> {
    optimistic_update: Box<dyn Fn(&T) -> U>,
    rollback: Box<dyn Fn(&U) -> ()>,
    submit_action: Box<dyn Action<Input = T>>,
}

impl<T, U> OptimisticFormSubmit<T, U> {
    pub async fn submit(&self, form_data: T, app_state: &mut AppState) -> SubmitResult<U> {
        // Apply optimistic update immediately
        let optimistic_result = (self.optimistic_update)(&form_data);
        
        // Submit to server
        match self.submit_action.execute(form_data).await {
            Ok(server_result) => Ok(server_result),
            Err(error) => {
                // Rollback optimistic update
                (self.rollback)(&optimistic_result);
                Err(error)
            }
        }
    }
}

// Usage example
let optimistic_submit = OptimisticFormSubmit::new()
    .optimistic_update(|user_data| {
        // Immediately update UI
        app_state.users.push(user_data.into());
    })
    .rollback(|_| {
        // Remove the optimistically added user
        app_state.users.pop();
    })
    .action(CreateUserAction::new())
    .build();
```

---

## 4. Error Handling and Display Strategies

### 4.1 Error Type Hierarchy

```rust
#[derive(Debug, Clone)]
pub enum FormError {
    Validation(ValidationErrors),
    Submit(SubmitError),
    Network(NetworkError),
    Server(ServerError),
}

#[derive(Debug, Clone)]
pub struct ValidationErrors {
    field_errors: HashMap<String, Vec<FieldError>>,
    form_errors: Vec<FormError>,
}

#[derive(Debug, Clone)]
pub struct FieldError {
    message: String,
    severity: ErrorSeverity,
    error_type: ErrorType,
}

#[derive(Debug, Clone)]
pub enum ErrorSeverity {
    Info,      // Informational message
    Warning,   // Warning but not blocking
    Error,     // Blocking error
    Critical,  // Critical system error
}

#[derive(Debug, Clone)]
pub enum ErrorType {
    Required,
    Format,
    Length,
    Range,
    Pattern,
    Async,
    Custom(String),
}
```

### 4.2 Error Display Components

```rust
// Error display strategies
pub trait ErrorDisplayStrategy {
    fn display_field_error(&self, error: &FieldError, field_name: &str) -> ComponentOutput;
    fn display_form_errors(&self, errors: &ValidationErrors) -> ComponentOutput;
}

pub struct InlineErrorDisplay;
impl ErrorDisplayStrategy for InlineErrorDisplay {
    fn display_field_error(&self, error: &FieldError, field_name: &str) -> ComponentOutput {
        Components::error_message(
            Some(error.message.clone()),
            error.severity.into(),
            format!("{}-error", field_name) // ID for ARIA linking
        )
    }
}

pub struct SummaryErrorDisplay;
impl ErrorDisplayStrategy for SummaryErrorDisplay {
    fn display_form_errors(&self, errors: &ValidationErrors) -> ComponentOutput {
        let error_list = errors.field_errors.iter()
            .map(|(field, errs)| {
                Components::error_summary_item(field, &errs[0].message)
            })
            .collect();
            
        Components::error_summary("Please fix the following errors:", error_list)
    }
}
```

### 4.3 Error Recovery Patterns

```rust
pub struct ErrorRecoveryStrategy {
    auto_retry: bool,
    max_retries: usize,
    backoff_strategy: BackoffStrategy,
    user_guidance: ErrorGuidance,
}

pub enum ErrorGuidance {
    Suggestions(Vec<String>),
    HelpLink(String),
    ContactSupport,
    AutoFix(Box<dyn Fn(&mut FormState) -> ()>),
}

// Example: Auto-fix common email typos
pub struct EmailTypoFixer;
impl EmailTypoFixer {
    pub fn suggest_corrections(email: &str) -> Vec<String> {
        // Common typos: gmial.com -> gmail.com
        let common_fixes = [
            ("gmial.com", "gmail.com"),
            ("yaho.com", "yahoo.com"),
            ("hotmial.com", "hotmail.com"),
        ];
        
        common_fixes.iter()
            .filter_map(|(typo, correct)| {
                if email.contains(typo) {
                    Some(email.replace(typo, correct))
                } else {
                    None
                }
            })
            .collect()
    }
}
```

---

## 5. Accessibility Implementation Guide

### 5.1 ARIA Attributes and Labels

**Required ARIA Patterns:**

```rust
pub struct AccessibilityConfig {
    pub auto_labels: bool,           // Automatically generate aria-label
    pub error_announcement: bool,    // Use aria-live for error announcements
    pub description_linking: bool,   // Link help text with aria-describedby
    pub validation_timing: bool,     // Announce validation results
    pub keyboard_navigation: bool,   // Full keyboard support
}

impl Default for AccessibilityConfig {
    fn default() -> Self {
        Self {
            auto_labels: true,
            error_announcement: true,
            description_linking: true,
            validation_timing: true,
            keyboard_navigation: true,
        }
    }
}
```

**Implementation in Web Components:**

```rust
// Enhanced web components with accessibility
impl FormComponents for WebComponents {
    fn text_input<T>(&self, field: &FieldBuilder<T>, /* ... */) -> Self::Output {
        let field_id = field.id();
        let label_id = format!("{}-label", field_id);
        let error_id = format!("{}-error", field_id);
        let help_id = format!("{}-help", field_id);
        
        let mut describedby_ids = Vec::new();
        if field.has_help_text() {
            describedby_ids.push(help_id.clone());
        }
        if field.has_errors() {
            describedby_ids.push(error_id.clone());
        }
        
        WebComponent(Box::new(
            el::div((
                // Label with proper association
                el::label(field.label())
                    .attr("for", &field_id)
                    .attr("id", &label_id),
                    
                // Input with full ARIA support
                el::input(())
                    .attr("id", &field_id)
                    .attr("name", field.name())
                    .attr("type", field.input_type().to_string())
                    .attr("required", if field.required() { "required" } else { "" })
                    .attr("aria-invalid", if field.has_errors() { "true" } else { "false" })
                    .attr("aria-describedby", describedby_ids.join(" "))
                    .on_input(/* ... */),
                    
                // Help text
                if field.has_help_text() {
                    el::div(field.help_text())
                        .attr("id", &help_id)
                        .attr("class", "help-text")
                } else {
                    el::div("") // Empty placeholder
                },
                
                // Error messages with live region
                if field.has_errors() {
                    el::div(field.errors().first().unwrap().message.clone())
                        .attr("id", &error_id)
                        .attr("class", "field-error")
                        .attr("role", "alert")
                        .attr("aria-live", "polite")
                } else {
                    el::div("") // Empty placeholder
                },
            ))
            .attr("class", "form-field")
        ))
    }
}
```

### 5.2 Keyboard Navigation

```rust
pub struct KeyboardNavigation {
    tab_order: Vec<String>,          // Field IDs in tab order
    escape_handling: bool,           // Clear field on Escape
    enter_handling: EnterBehavior,   // What Enter does
    arrow_navigation: bool,          // Arrow keys for radio/checkbox groups
}

pub enum EnterBehavior {
    Submit,                 // Submit form on Enter
    NextField,             // Move to next field
    Ignore,                // Do nothing
    Custom(Box<dyn Fn()>), // Custom handler
}

// Implementation for keyboard events
impl KeyboardNavigation {
    pub fn handle_keydown(&self, event: KeyEvent, form_state: &mut FormState) {
        match event.key.as_str() {
            "Tab" => self.handle_tab(event, form_state),
            "Enter" => self.handle_enter(event, form_state),
            "Escape" => self.handle_escape(event, form_state),
            "ArrowUp" | "ArrowDown" => self.handle_arrows(event, form_state),
            _ => {}
        }
    }
    
    fn handle_tab(&self, event: KeyEvent, form_state: &mut FormState) {
        if event.shift_key {
            form_state.focus_previous_field();
        } else {
            form_state.focus_next_field();
        }
        event.prevent_default();
    }
}
```

### 5.3 Screen Reader Support

```rust
pub struct ScreenReaderAnnouncements {
    validation_announcements: bool,
    progress_announcements: bool,
    success_announcements: bool,
    error_announcements: bool,
}

impl ScreenReaderAnnouncements {
    pub fn announce_validation_result(&self, field_name: &str, result: &ValidationResult) {
        match result {
            ValidationResult::Valid => {
                if self.validation_announcements {
                    self.announce(&format!("{} is valid", field_name), AriaPoliteness::Polite);
                }
            }
            ValidationResult::Invalid(errors) => {
                if self.error_announcements {
                    let message = format!("{} has errors: {}", 
                        field_name, 
                        errors.iter().map(|e| &e.message).collect::<Vec<_>>().join(", ")
                    );
                    self.announce(&message, AriaPoliteness::Assertive);
                }
            }
        }
    }
    
    fn announce(&self, message: &str, politeness: AriaPoliteness) {
        // Create temporary live region for announcement
        let live_region = create_live_region(message, politeness);
        document().body().append_child(&live_region);
        
        // Remove after announcement (screen readers cache the content)
        set_timeout(|| {
            live_region.remove();
        }, Duration::from_secs(1));
    }
}

pub enum AriaPoliteness {
    Polite,    // Announces when user is idle
    Assertive, // Announces immediately
    Off,       // No announcement
}
```

### 5.4 Accessibility Testing Checklist

**Automated Checks:**
- [ ] All form inputs have associated labels
- [ ] Error messages are linked via `aria-describedby`
- [ ] Invalid fields have `aria-invalid="true"`
- [ ] Required fields are marked with `required` attribute
- [ ] Form has proper heading structure (h1, h2, etc.)
- [ ] Color contrast meets WCAG AA standards (4.5:1)

**Manual Testing:**
- [ ] Tab navigation reaches all interactive elements
- [ ] Focus indicators are visible and high contrast
- [ ] Screen reader announces all form state changes
- [ ] Form can be completed using only keyboard
- [ ] Error messages are clear and actionable
- [ ] Success messages are announced to screen readers

**Screen Reader Testing:**
- [ ] Test with NVDA (Windows)
- [ ] Test with JAWS (Windows) 
- [ ] Test with VoiceOver (macOS)
- [ ] Test with Orca (Linux)

---

## 6. Code Examples for Common Form Patterns

### 6.1 Simple Contact Form

```rust
// 1. Define the form schema
pub struct ContactFormSchema {
    pub name: Field<String>,
    pub email: Field<String>,
    pub subject: Field<String>,
    pub message: Field<String>,
    pub newsletter: Field<bool>,
}

impl FormSchema for ContactFormSchema {
    fn define() -> Self {
        Self {
            name: Field::new("name")
                .required("Please enter your name")
                .min_length(2, "Name must be at least 2 characters"),
                
            email: Field::new("email")
                .required("Email address is required")
                .email("Please enter a valid email address"),
                
            subject: Field::new("subject")
                .required("Please enter a subject")
                .max_length(100, "Subject must be less than 100 characters"),
                
            message: Field::new("message")
                .required("Please enter your message")
                .min_length(10, "Message must be at least 10 characters")
                .max_length(1000, "Message must be less than 1000 characters"),
                
            newsletter: Field::new("newsletter")
                .default_value(false),
        }
    }
}

// 2. Create the form component
pub fn contact_form_view(state: &mut AppState) -> ComponentOutput {
    let form = Form::<ContactFormSchema>::new()
        .mode(ValidationMode::OnSubmit)
        .re_validate_mode(ValidationMode::OnChange)
        .build();
    
    let submit_action = create_contact_submit_action();
    
    let name_field = Components::text_input(
        &form.field(&form.schema.name)
            .label("Full Name")
            .placeholder("Enter your full name")
            .build(),
        state.contact_form.name.clone(),
        |state, value| { state.contact_form.name = value; }
    );
    
    let email_field = Components::email_input(
        &form.field(&form.schema.email)
            .label("Email Address")
            .placeholder("you@example.com")
            .help_text("We'll never share your email address")
            .build(),
        state.contact_form.email.clone(),
        |state, value| { state.contact_form.email = value; }
    );
    
    let subject_field = Components::text_input(
        &form.field(&form.schema.subject)
            .label("Subject")
            .placeholder("What is this about?")
            .build(),
        state.contact_form.subject.clone(),
        |state, value| { state.contact_form.subject = value; }
    );
    
    let message_field = Components::textarea_input(
        &form.field(&form.schema.message)
            .label("Message")
            .placeholder("Tell us more...")
            .rows(5)
            .build(),
        state.contact_form.message.clone(),
        |state, value| { state.contact_form.message = value; }
    );
    
    let newsletter_field = Components::checkbox_input(
        &form.field(&form.schema.newsletter)
            .label("Subscribe to our newsletter")
            .build(),
        state.contact_form.newsletter,
        |state, value| { state.contact_form.newsletter = value; }
    );
    
    let submit_button = Components::submit_button(
        "Send Message",
        state.contact_form.submit_state.clone(),
        |state| {
            let form_data = ContactFormData {
                name: state.contact_form.name.clone(),
                email: state.contact_form.email.clone(),
                subject: state.contact_form.subject.clone(),
                message: state.contact_form.message.clone(),
                newsletter: state.contact_form.newsletter,
            };
            
            if let Ok(validated_data) = form.validate_data(&form_data) {
                state.contact_form.submit_state = SubmitState::Submitting;
                state.execute_action(SubmitContactFormAction::new(validated_data));
            }
        }
    );
    
    // Form layout with error summary
    let form_content = vec![
        // Error summary at top (only shown if there are errors)
        if form.has_errors() {
            Components::error_summary(
                "Please fix the following errors:",
                form.get_all_errors()
            )
        } else {
            Components::empty()
        },
        
        name_field,
        email_field,
        subject_field,
        message_field,
        newsletter_field,
        submit_button,
    ];
    
    Components::form(
        &form,
        |state, validated_data| {
            state.execute_action(SubmitContactFormAction::new(validated_data));
        },
        form_content
    )
}

// 3. Form state in AppState
#[derive(Default)]
pub struct ContactFormState {
    pub name: String,
    pub email: String,
    pub subject: String,
    pub message: String,
    pub newsletter: bool,
    pub submit_state: SubmitState,
    pub errors: ValidationErrors,
}
```

### 6.2 Multi-Step Registration Form

```rust
// Multi-step form with progress indicator
pub struct RegistrationWizard {
    current_step: RegistrationStep,
    steps: Vec<Box<dyn FormStep>>,
    progress: f32,
    data: RegistrationData,
}

#[derive(Clone)]
pub enum RegistrationStep {
    PersonalInfo,
    AccountSetup,
    Preferences,
    Confirmation,
}

pub trait FormStep {
    type Data;
    
    fn render(&self, data: &Self::Data, state: &mut AppState) -> ComponentOutput;
    fn validate(&self, data: &Self::Data) -> ValidationResult;
    fn can_proceed(&self, data: &Self::Data) -> bool;
    fn next_step(&self) -> Option<RegistrationStep>;
}

// Step 1: Personal Information
pub struct PersonalInfoStep;
impl FormStep for PersonalInfoStep {
    type Data = PersonalInfoData;
    
    fn render(&self, data: &Self::Data, state: &mut AppState) -> ComponentOutput {
        let first_name = Components::text_input(
            &Field::new("first_name")
                .label("First Name")
                .required("First name is required")
                .build(),
            data.first_name.clone(),
            |state, value| { state.registration.personal.first_name = value; }
        );
        
        let last_name = Components::text_input(
            &Field::new("last_name")
                .label("Last Name")
                .required("Last name is required")
                .build(),
            data.last_name.clone(),
            |state, value| { state.registration.personal.last_name = value; }
        );
        
        let date_of_birth = Components::date_input(
            &Field::new("date_of_birth")
                .label("Date of Birth")
                .required("Date of birth is required")
                .max_date(chrono::Utc::now().date_naive(), "Must be a past date")
                .build(),
            data.date_of_birth,
            |state, value| { state.registration.personal.date_of_birth = value; }
        );
        
        Components::form_step(
            "Personal Information",
            "Tell us about yourself",
            1, 4, // step 1 of 4
            vec![first_name, last_name, date_of_birth]
        )
    }
    
    fn validate(&self, data: &Self::Data) -> ValidationResult {
        let mut errors = ValidationErrors::new();
        
        if data.first_name.trim().is_empty() {
            errors.add_field_error("first_name", "First name is required");
        }
        
        if data.last_name.trim().is_empty() {
            errors.add_field_error("last_name", "Last name is required");
        }
        
        if let Some(dob) = data.date_of_birth {
            let age = (chrono::Utc::now().date_naive() - dob).num_days() / 365;
            if age < 13 {
                errors.add_field_error("date_of_birth", "Must be at least 13 years old");
            }
        } else {
            errors.add_field_error("date_of_birth", "Date of birth is required");
        }
        
        if errors.is_empty() {
            ValidationResult::Valid
        } else {
            ValidationResult::Invalid(errors)
        }
    }
}

// Wizard navigation
pub fn registration_wizard_view(state: &mut AppState) -> ComponentOutput {
    let wizard = &state.registration_wizard;
    
    let progress_bar = Components::progress_bar(
        wizard.progress,
        &format!("Step {} of 4", wizard.current_step_number())
    );
    
    let current_step_view = wizard.current_step().render(
        &wizard.data, 
        state
    );
    
    let navigation = Components::wizard_navigation(
        wizard.can_go_back(),
        wizard.can_proceed(),
        |state| state.registration_wizard.go_back(),
        |state| state.registration_wizard.go_forward(),
    );
    
    Components::wizard_container(
        "Create Your Account",
        vec![progress_bar, current_step_view, navigation]
    )
}
```

### 6.3 Dynamic Form with Conditional Fields

```rust
// Form that changes based on user selections
pub struct DynamicUserPreferencesForm {
    user_type: UserType,
    notification_settings: NotificationSettings,
    billing_info: Option<BillingInfo>,
}

#[derive(Clone, PartialEq)]
pub enum UserType {
    Individual,
    Business,
    NonProfit,
}

pub fn dynamic_preferences_form(state: &mut AppState) -> ComponentOutput {
    let form_data = &state.user_preferences_form;
    
    // User type selector (affects what other fields are shown)
    let user_type_field = Components::radio_group(
        &Field::new("user_type")
            .label("Account Type")
            .required("Please select an account type")
            .build(),
        vec![
            ("individual", "Individual", UserType::Individual),
            ("business", "Business", UserType::Business),
            ("nonprofit", "Non-Profit", UserType::NonProfit),
        ],
        form_data.user_type.clone(),
        |state, user_type| {
            state.user_preferences_form.user_type = user_type;
            // Clear conditional fields when user type changes
            if user_type != UserType::Business {
                state.user_preferences_form.billing_info = None;
            }
        }
    );
    
    let mut form_fields = vec![user_type_field];
    
    // Conditional fields based on user type
    match form_data.user_type {
        UserType::Business => {
            let company_name = Components::text_input(
                &Field::new("company_name")
                    .label("Company Name")
                    .required("Company name is required for business accounts")
                    .build(),
                form_data.company_name.clone().unwrap_or_default(),
                |state, value| {
                    state.user_preferences_form.company_name = Some(value);
                }
            );
            
            let tax_id = Components::text_input(
                &Field::new("tax_id")
                    .label("Tax ID")
                    .pattern(r"^\\d{2}-\\d{7}$", "Tax ID format: XX-XXXXXXX")
                    .build(),
                form_data.tax_id.clone().unwrap_or_default(),
                |state, value| {
                    state.user_preferences_form.tax_id = Some(value);
                }
            );
            
            form_fields.extend(vec![company_name, tax_id]);
        },
        
        UserType::NonProfit => {
            let organization_name = Components::text_input(
                &Field::new("organization_name")
                    .label("Organization Name")
                    .required("Organization name is required")
                    .build(),
                form_data.organization_name.clone().unwrap_or_default(),
                |state, value| {
                    state.user_preferences_form.organization_name = Some(value);
                }
            );
            
            let ein = Components::text_input(
                &Field::new("ein")
                    .label("EIN (Employer Identification Number)")
                    .pattern(r"^\\d{2}-\\d{7}$", "EIN format: XX-XXXXXXX")
                    .build(),
                form_data.ein.clone().unwrap_or_default(),
                |state, value| {
                    state.user_preferences_form.ein = Some(value);
                }
            );
            
            form_fields.extend(vec![organization_name, ein]);
        },
        
        UserType::Individual => {
            // Individual accounts might have different conditional fields
        }
    }
    
    // Notification preferences (always shown)
    let email_notifications = Components::checkbox_input(
        &Field::new("email_notifications")
            .label("Email Notifications")
            .help_text("Receive updates and announcements via email")
            .build(),
        form_data.notification_settings.email,
        |state, value| {
            state.user_preferences_form.notification_settings.email = value;
        }
    );
    
    // Conditional notification frequency (only if email notifications enabled)
    if form_data.notification_settings.email {
        let notification_frequency = Components::select_input(
            &Field::new("notification_frequency")
                .label("Email Frequency")
                .required("Please select a frequency")
                .build(),
            vec![
                ("immediate", "Immediate"),
                ("daily", "Daily Digest"),
                ("weekly", "Weekly Summary"),
            ],
            form_data.notification_settings.frequency.clone(),
            |state, value| {
                state.user_preferences_form.notification_settings.frequency = value;
            }
        );
        
        form_fields.push(notification_frequency);
    }
    
    form_fields.push(email_notifications);
    
    Components::form(
        &Form::<DynamicUserPreferencesSchema>::new()
            .conditional_validation(true)
            .build(),
        |state, validated_data| {
            state.execute_action(SaveUserPreferencesAction::new(validated_data));
        },
        form_fields
    )
}
```

### 6.4 File Upload Form with Progress

```rust
pub struct FileUploadForm {
    files: Vec<FileUpload>,
    upload_state: UploadState,
    max_files: usize,
    max_file_size: u64,
    accepted_types: Vec<String>,
}

#[derive(Clone)]
pub struct FileUpload {
    id: Uuid,
    name: String,
    size: u64,
    file_type: String,
    progress: f32,
    state: FileUploadState,
    preview_url: Option<String>,
}

#[derive(Clone)]
pub enum FileUploadState {
    Pending,
    Uploading,
    Completed,
    Error(String),
}

pub fn file_upload_form(state: &mut AppState) -> ComponentOutput {
    let form = &state.file_upload_form;
    
    // File drop zone
    let drop_zone = Components::file_drop_zone(
        "Drag and drop files here, or click to select",
        form.accepted_types.clone(),
        form.max_file_size,
        |state, files| {
            for file in files {
                if state.file_upload_form.files.len() < form.max_files {
                    state.file_upload_form.add_file(file);
                }
            }
        }
    );
    
    // File list with individual progress bars
    let file_list = form.files.iter().map(|file| {
        Components::file_upload_item(
            &file.name,
            file.size,
            file.progress,
            file.state.clone(),
            file.preview_url.as_deref(),
            |state| {
                // Remove file
                state.file_upload_form.remove_file(file.id);
            }
        )
    }).collect::<Vec<_>>();
    
    // Overall progress
    let overall_progress = if !form.files.is_empty() {
        let total_progress: f32 = form.files.iter()
            .map(|f| f.progress)
            .sum();
        let average_progress = total_progress / form.files.len() as f32;
        
        Components::progress_bar(
            average_progress as f64,
            &format!("Uploading {} files...", form.files.len())
        )
    } else {
        Components::empty()
    };
    
    // Upload button
    let upload_button = Components::action_button(
        "Upload Files",
        AppColor::Primary,
        |state| {
            let files_to_upload: Vec<_> = state.file_upload_form.files.iter()
                .filter(|f| matches!(f.state, FileUploadState::Pending))
                .map(|f| f.clone())
                .collect();
                
            if !files_to_upload.is_empty() {
                state.execute_action(UploadFilesAction::new(files_to_upload));
            }
        }
    );
    
    // Form validation
    let validation_errors = {
        let mut errors = Vec::new();
        
        if form.files.is_empty() {
            errors.push("Please select at least one file to upload".to_string());
        }
        
        if form.files.len() > form.max_files {
            errors.push(format!("Maximum {} files allowed", form.max_files));
        }
        
        for file in &form.files {
            if file.size > form.max_file_size {
                errors.push(format!("{} is too large (max {} MB)", 
                    file.name, 
                    form.max_file_size / 1024 / 1024
                ));
            }
            
            if !form.accepted_types.contains(&file.file_type) {
                errors.push(format!("{} is not an accepted file type", file.name));
            }
        }
        
        errors
    };
    
    let error_display = if !validation_errors.is_empty() {
        Components::error_summary(
            "Upload Issues:",
            validation_errors.iter().map(|e| e.as_str()).collect()
        )
    } else {
        Components::empty()
    };
    
    Components::form_container(
        "Upload Files",
        vec![
            drop_zone,
            error_display,
            overall_progress,
            Components::simple_flex_column(file_list),
            upload_button,
        ]
    )
}

// File upload action with progress updates
pub struct UploadFilesAction {
    files: Vec<FileUpload>,
}

impl Action for UploadFilesAction {
    type Input = Vec<FileUpload>;
    type Output = UploadResult;
    
    async fn execute(&self, input: Self::Input) -> Result<Self::Output, ActionError> {
        let mut results = Vec::new();
        
        for file in input {
            // Update file state to uploading
            self.update_file_state(file.id, FileUploadState::Uploading);
            
            // Upload with progress updates
            let upload_result = self.upload_file_with_progress(
                file,
                |progress| {
                    // Progress callback
                    self.update_file_progress(file.id, progress);
                }
            ).await;
            
            match upload_result {
                Ok(url) => {
                    self.update_file_state(file.id, FileUploadState::Completed);
                    results.push(UploadedFile { id: file.id, url });
                },
                Err(error) => {
                    self.update_file_state(file.id, 
                        FileUploadState::Error(error.to_string())
                    );
                }
            }
        }
        
        Ok(UploadResult { files: results })
    }
}
```

---

## 7. Implementation Roadmap

### Phase 1: Core Foundation (Weeks 1-2)
- [ ] Define base traits and types (`FormSchema`, `Field`, `ValidationRule`)
- [ ] Implement basic validation DSL with fluent API
- [ ] Create form state management system
- [ ] Add basic error handling and display
- [ ] Integrate with existing `AppComponents` trait

### Phase 2: Input Components (Weeks 3-4)
- [ ] Implement all input types (text, email, password, number, checkbox, radio, select, textarea)
- [ ] Add accessibility attributes and ARIA support
- [ ] Create field validation and error display
- [ ] Implement keyboard navigation
- [ ] Add form layout components

### Phase 3: Advanced Features (Weeks 5-6)
- [ ] Async validation with debouncing
- [ ] Multi-step form wizard
- [ ] Conditional field display
- [ ] File upload with progress
- [ ] Form serialization and persistence

### Phase 4: Platform Integration (Weeks 7-8)
- [ ] Server-side validation integration
- [ ] Action<T> integration for form submission
- [ ] Optimistic updates and error recovery
- [ ] Cross-platform component implementations
- [ ] Performance optimization

### Phase 5: Testing & Documentation (Weeks 9-10)
- [ ] Comprehensive accessibility testing
- [ ] Unit tests for all validation rules
- [ ] Integration tests for form workflows
- [ ] Documentation and usage examples
- [ ] Performance benchmarking

### Phase 6: Advanced Patterns (Weeks 11-12)
- [ ] Dynamic form generation from schemas
- [ ] Form templates and reusable patterns
- [ ] Integration with external validation services
- [ ] Advanced error recovery strategies
- [ ] Monitoring and analytics integration

---

## Conclusion

This forms and validation system design for Shylem provides a comprehensive, type-safe, and accessible foundation for handling all form interactions across web and native platforms. Key innovations include:

1. **Type-Safe Validation DSL** - Compile-time guarantees with runtime flexibility
2. **Cross-Platform Architecture** - Single API works on web, native, and server
3. **Accessibility by Default** - ARIA attributes and keyboard navigation built-in  
4. **Progressive Enhancement** - Forms work without JavaScript
5. **Modern Patterns** - Async validation, optimistic updates, and error recovery

The system balances developer experience with user experience, providing powerful abstractions while maintaining excellent performance and accessibility. The phased implementation approach ensures steady progress while allowing for iterative feedback and refinement.

**Next Steps:**
1. Review and approve this design specification
2. Begin implementation with Phase 1 foundation work
3. Create proof-of-concept forms using the proposed API
4. Gather feedback from team and iterate on the design

---

**Document Status**: Draft for Review  
**Last Updated**: 2025-08-12  
**Version**: 1.0