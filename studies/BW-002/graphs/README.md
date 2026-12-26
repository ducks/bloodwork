# Four-module graphs

The DOT files come from the complete smoke run, seed 42. An edge points
to the supplier. At this size some graphs share substructures. The full
model.json includes transitive counts. For larger examples use pressure-generate.
Render with Graphviz using `dot -Tsvg heart.dot -o heart.svg` or read the
following adjacency diagrams. An omitted node has no outgoing edge.

## Artery

```mermaid
graph LR
    m0;
    m1;
    m1 --> m0;
    m2;
    m2 --> m1;
    m3;
    m3 --> m2;
```

## Branching

```mermaid
graph LR
    m0;
    m1;
    m1 --> m0;
    m2;
    m2 --> m1;
    m3;
    m3 --> m2;
```

## Capillary

```mermaid
graph LR
    m0;
    m1;
    m2;
    m3;
```

## Circulation

```mermaid
graph LR
    m0;
    m1;
    m1 --> m0;
    m2;
    m2 --> m0;
    m3;
    m3 --> m1;
```

## Congestion

```mermaid
graph LR
    m0;
    m1;
    m1 --> m0;
    m2;
    m2 --> m0;
    m2 --> m1;
    m3;
    m3 --> m0;
    m3 --> m1;
    m3 --> m2;
```

## Diamond

```mermaid
graph LR
    m0;
    m1;
    m1 --> m0;
    m2;
    m2 --> m0;
    m3;
    m3 --> m1;
    m3 --> m2;
```

## Heart

```mermaid
graph LR
    m0;
    m1;
    m1 --> m0;
    m2;
    m2 --> m0;
    m3;
    m3 --> m0;
```

## Vascular

```mermaid
graph LR
    m0;
    m1;
    m1 --> m0;
    m2;
    m2 --> m0;
    m2 --> m1;
    m3;
    m3 --> m0;
    m3 --> m1;
    m3 --> m2;
```
