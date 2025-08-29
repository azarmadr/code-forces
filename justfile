default: (rust "problems/2131/C")

get problem:
  codeforces-extractor {{problem}} -s problems/{{problem}}

rust problem:
  cd {{problem}} && \
    rustc --edition=2024 -O -C link-args=/STACK:268435456 -osol_rs sol.rs
  cd {{problem}} && cat 0.in | ./sol_rs

nu problem:
  cd {{problem}} && nu sol.nu 0.in
