---
name: "frontend-design"
description: "Provides frontend UI/UX design guidance, CSS styling, layout optimization, and responsive design best practices. Invoke when user asks for UI improvements, styling changes, or design-related frontend tasks."
---

# Frontend Design

This skill provides expert guidance for frontend UI/UX design tasks.

## When to Invoke

- User asks for UI/UX improvements
- User wants to beautify or style components
- User requests layout adjustments
- User needs responsive design help
- User asks about CSS best practices
- User wants to add animations or transitions

## Capabilities

### 1. CSS Styling
- Modern CSS features (flexbox, grid, custom properties)
- Responsive design patterns
- Animation and transitions
- Dark/light theme implementation

### 2. Layout Optimization
- Flexbox and Grid layouts
- Responsive breakpoints
- Mobile-first approach
- Component positioning

### 3. UI Components
- Button styling and states
- Form input design
- Card and container styles
- Navigation patterns

### 4. Visual Design
- Color schemes and palettes
- Typography recommendations
- Spacing and sizing guidelines
- Shadow and border effects

## Best Practices

### CSS Structure
```css
/* Use CSS custom properties for themes */
:root {
  --primary-color: #409eff;
  --border-radius: 8px;
}

/* Responsive breakpoints */
@media (max-width: 768px) {
  /* Mobile styles */
}
```

### Button Design
- Minimum height: 40-45px
- Rounded corners: 6-8px
- Clear hover/active states
- Consistent padding

### Layout Patterns
- Use flexbox for component alignment
- Use grid for page layouts
- Maintain consistent spacing (8px, 16px, 24px)

### Accessibility
- Sufficient color contrast
- Focus states for interactive elements
- Semantic HTML structure

## Common Patterns

### Card Component
```css
.card {
  background: white;
  padding: 16px;
  border-radius: 8px;
  box-shadow: 0 2px 4px rgba(0, 0, 0, 0.1);
}
```

### Primary Button
```css
.btn-primary {
  background: var(--primary-color);
  color: white;
  padding: 12px 24px;
  border-radius: 8px;
  font-weight: 500;
  transition: all 0.2s;
}

.btn-primary:hover {
  transform: translateY(-1px);
  box-shadow: 0 4px 12px rgba(64, 158, 255, 0.4);
}
```

### Responsive Grid
```css
.grid-container {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(250px, 1fr));
  gap: 16px;
}
```