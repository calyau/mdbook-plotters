# The C2 calculation

A ratio of two spans 1200 cents. At {{#ms harmonics param:threshold precision=0}}
cents, the first qualifying partials are
{{#ms harmonics::first-below coordinate}} and
{{#ms harmonics::first-below next:partial}}. Their interval is
{{#ms harmonics::first-below result:interval}}.

```mathscribe,equation
calculation = "harmonics"
expression = "interval"
```

```mathscribe,worked-example
calculation = "harmonics"
expression = "interval"
at = "first-below"
precision = 6
```

```mathscribe,table
calculation = "harmonics"
caption = "Intervals near the first semitone"
columns = ["coordinate", "column:interval"]
range = [16, 19]
precision = 2
```

```mathscribe,provenance
calculation = "harmonics"
```

At {{#ms harmonics param:threshold precision=0 variant=narrow}} cents, the
first qualifying partial is {{#ms harmonics::first-below coordinate variant=narrow}}.
