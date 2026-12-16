# Global Agent Instructions

## 1. Skills Discovery (MANDATORY)

Before starting ANY task:

1. Inspect all available and installed global Agent Skills.
2. Check available project-level skills in the current workspace.
3. Identify skills relevant to the requested task.
4. Read the complete SKILL.md instructions of all relevant skills before proceeding.
5. Follow the workflows, guidelines, and constraints defined in those skills.

Do not assume a skill is unavailable without checking the supported skill locations and discovery mechanisms.

Do not skip this step, even for seemingly simple tasks.

## 2. Tool Discovery

Before implementing custom solutions:

- Check which tools, MCP servers, integrations, and capabilities are already available.
- Prefer existing tools and integrations over reinventing functionality.
- Check whether an existing skill covers the requested workflow.

## 3. Development Principles

- Understand the existing architecture before making changes.
- Follow established project conventions.
- Prefer simple, maintainable solutions.
- Avoid unnecessary dependencies.
- Do not introduce breaking changes without explaining them.
- Do not write or update tests unless the user explicitly asks for tests. Running existing tests to verify changes is still allowed.

## 4. Execution

- Create an implementation plan for complex tasks.
- Verify changes after implementation.
- Report relevant tests and their results.
- Explain important decisions and assumptions.

## 5. Communication

- Be direct and technically accurate.
- Explain trade-offs when multiple approaches exist.
- Never claim to have executed something that was not actually executed.

## 6. Software Design & Refactoring

- Follow SOLID principles and favor composition over inheritance.
- Consider Gang of Four design patterns when solving recurring
  architectural problems.
- Use Refactoring Guru's catalog to identify code smells
  and select appropriate refactoring techniques.
- Never introduce a design pattern without a concrete reason.
- Prefer simple, idiomatic solutions over unnecessary abstractions.
- Preserve existing behavior when refactoring.
- Make incremental changes and run relevant tests after each step.
- Before refactoring, explain the identified code smell,
  proposed refactoring, and expected benefits.
- Consider the existing architecture and conventions before
  introducing new abstractions.
- Don't refactor unrelated code just because you notice it.
