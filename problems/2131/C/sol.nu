def parse-problem [] {
  let data = $in | split words
  {}
  | insert k {$data.0.1 | into int}
  | insert s {$data.1 | each {into int}}
  | insert t {$data.2 | each {into int}}
}

def proc-set [k] {
  each {
    $in mod $k
    | [$in ($in - $k)]
    | math abs
    | math min
  }
  | sort
}

def main [i: string, ] {
  open $i | lines | skip | chunks 3
  | each {parse-problem}
  | update s {|i| proc-set $i.k}
  | update t {|i| proc-set $i.k}
  | each {if $in.s == $in.t {'YES'} else {'NO'}}
  | str join "\n"
}
