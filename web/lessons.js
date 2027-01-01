// The lessons of the tutorial. `text` has paragraphs; words in backquotes are code.
// A lesson is done when the script prints what `answer` prints. web/test.mjs runs both.

const orders = `order,day,city,product,price,quantity
1,2026-01-05,Istanbul,tea,4.50,10
2,2026-01-17,Lima,coffee,12.00,2
3,2026-01-30,Nairobi,coffee,11.50,4
4,2026-02-02,Istanbul,coffee,12.50,1
5,2026-02-14,Lima,tea,4.00,6
6,2026-02-27,Osaka,tea,6.00,3
7,2026-03-03,Nairobi,tea,3.50,12
8,2026-03-19,Osaka,coffee,14.00,2
`;

const people = `name,age,city
Ada,36,London
Bora,,Izmir
Chen,29,Taipei
Dee,41,Izmir
Eve,,Oslo
`;

const cities = `city,country
Istanbul,Türkiye
Lima,Peru
Nairobi,Kenya
Osaka,Japan
`;

export const lessons = [
  {
    title: "Load a file and look at it",
    text: [
      "A script starts from a file. `load` reads it, and `show` prints the first rows.",
      "The sign `|>` passes a table on to the next step. Read it as “then”: load the orders, then show them.",
    ],
    task: "Add a step that keeps only the first 3 rows: `take 3`. It goes before `show`.",
    files: { "orders.csv": orders },
    script: `load "orders.csv"
    |> show
`,
    hint: "Every step is on its own line and starts with `|>`.",
    answer: `load "orders.csv"
    |> take 3
    |> show
`,
  },
  {
    title: "Keep the rows you need",
    text: [
      "`where` keeps the rows for which something is true. Text goes in quotes, and equality is written `==`.",
      "Join conditions with `and` or `or`.",
      "Try a wrong column name, such as `prise`. Quartile knows the columns of your file, so it stops before it starts and points at the mistake.",
    ],
    task: "Show the coffee orders with a price above 12.",
    files: { "orders.csv": orders },
    script: `load "orders.csv"
    |> where product == "tea"
    |> show
`,
    hint: "`where product == \"coffee\" and price > ...`",
    answer: `load "orders.csv"
    |> where product == "coffee" and price > 12
    |> show
`,
  },
  {
    title: "Calculate new columns",
    text: [
      "`derive` adds a column. Give it a name and a calculation with the other columns.",
      "`select` keeps only the columns you name, in that order.",
    ],
    task: "Add a column `paid`, which is the price times the quantity. Then show only `order` and `paid`.",
    files: { "orders.csv": orders },
    script: `load "orders.csv"
    |> derive cheap = price < 5
    |> select order, cheap
    |> show
`,
    hint: "Multiply with `*`.",
    answer: `load "orders.csv"
    |> derive paid = price * quantity
    |> select order, paid
    |> show
`,
  },
  {
    title: "Say what a missing value means",
    text: [
      "Two people in this file have no age. Run the script: Quartile does not guess. It tells you how many values are missing and asks what to do.",
      "`drop missing age` leaves those rows out. `age ?? 0` uses 0 instead. Which one is right depends on your question.",
    ],
    task: "Leave out the people without an age, and show those older than 30.",
    files: { "people.csv": people },
    script: `load "people.csv"
    |> where age > 30
    |> show
`,
    hint: "The step `drop missing age` has to come first.",
    answer: `load "people.csv"
    |> drop missing age
    |> where age > 30
    |> show
`,
  },
  {
    title: "Summarize groups",
    text: [
      "`group` makes one row for each different value of a column. Between `{` and `}` you say what to calculate for each group.",
      "Some of the aggregates are `count()`, `sum(...)`, `mean(...)`, `median(...)`, `min(...)` and `max(...)`.",
    ],
    task: "For each city, calculate `total`, the sum of price times quantity.",
    files: { "orders.csv": orders },
    script: `load "orders.csv"
    |> group city { orders = count() }
    |> show
`,
    hint: "An aggregate can take a calculation: `sum(price * quantity)`.",
    answer: `load "orders.csv"
    |> group city { total = sum(price * quantity) }
    |> show
`,
  },
  {
    title: "Sort, and name your tables",
    text: [
      "`let` gives a table a name, so that you can use it more than once.",
      "`sort price` puts the lowest price first. A `-` turns it around: `sort -price`.",
      "`compute` gives a single value instead of a table. `print` writes values.",
    ],
    task: "Show the 2 orders with the highest quantity. Leave the last line as it is.",
    files: { "orders.csv": orders },
    script: `let orders = load "orders.csv"

orders |> sort price |> take 2 |> show

print("orders:", orders |> compute count())
`,
    hint: "Sort by `-quantity`.",
    answer: `let orders = load "orders.csv"

orders |> sort -quantity |> take 2 |> show

print("orders:", orders |> compute count())
`,
  },
  {
    title: "Combine two files",
    text: [
      "`join` adds the columns of another table where a column has the same value in both. Here, `city` is in both files.",
      "`left_join` also keeps rows without a match; their new columns are then missing.",
    ],
    task: "Join the countries to the orders, and count the orders of each `country` in a column `n`.",
    files: { "orders.csv": orders, "cities.csv": cities },
    script: `let cities = load "cities.csv"

load "orders.csv"
    |> join cities on city
    |> show
`,
    hint: "Replace `show` with `group country { n = count() }`, and show the result.",
    answer: `let cities = load "cities.csv"

load "orders.csv"
    |> join cities on city
    |> group country { n = count() }
    |> show
`,
  },
  {
    title: "Write a function",
    text: [
      "A function starts with `fn`. You say which type every parameter has, and after `->` the type of the result. The last line is the result.",
      "Functions work in every step. They become machine code, so using one costs nothing extra.",
    ],
    task: "Change `paid` so that orders of 10 or more cost 20% less: multiply by 0.8 if `quantity >= 10`.",
    files: { "orders.csv": orders },
    script: `fn paid(price: float, quantity: int) -> float {
    price * quantity
}

load "orders.csv"
    |> derive paid = paid(price, quantity)
    |> select order, quantity, paid
    |> show
`,
    hint: "`if quantity >= 10 { ... } else { ... }`",
    answer: `fn paid(price: float, quantity: int) -> float {
    if quantity >= 10 { price * quantity * 0.8 } else { price * quantity }
}

load "orders.csv"
    |> derive paid = paid(price, quantity)
    |> select order, quantity, paid
    |> show
`,
  },
  {
    title: "Give your steps a name",
    text: [
      "A function can also take a whole table and give one back. Then it works like a step of your own.",
      "It can be used with any table that has the columns it needs.",
    ],
    task: "Write the function `best`: it sorts by `-price` and takes the first `n` rows. Use it to show the 3 dearest orders.",
    files: { "orders.csv": orders },
    script: `fn best(t: table, n: int) -> table {
    t |> take n
}

load "orders.csv"
    |> best(2)
    |> show
`,
    hint: "In the function: `t |> sort -price |> take n`.",
    answer: `fn best(t: table, n: int) -> table {
    t |> sort -price |> take n
}

load "orders.csv"
    |> best(3)
    |> show
`,
  },
  {
    title: "Work with dates and draw",
    text: [
      "A column of dates such as `2026-01-05` is read as dates. In a script, a date starts with `@`: `day >= @2026-02-01`.",
      "`month_start(day)` gives the first day of the month, which is useful for groups.",
      "`bars` draws a bar for each row.",
    ],
    task: "Draw the income of each month, not of each city: group by a column `month`.",
    files: { "orders.csv": orders },
    script: `load "orders.csv"
    |> group city { income = sum(price * quantity) }
    |> bars income by city
`,
    hint: "First `derive month = month_start(day)`.",
    answer: `load "orders.csv"
    |> derive month = month_start(day)
    |> group month { income = sum(price * quantity) }
    |> bars income by month
`,
  },
];
