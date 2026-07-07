// Day 18: Snailfish — 트리를 쓰지 않는 평탄(flat) 풀이.
//
// 핵심 아이디어: 브래킷을 버리고, 각 "잎(숫자)"마다 그 숫자가 몇 겹의 괄호 안에
// 있는지(= 중첩 깊이 depth)만 들고 다닌다.
//
//     [[1,2],3]   ->   [(1,2), (2,2), (3,1)]      // (값, 깊이)
//
// 이 표현에서 Day 18의 까다로운 두 연산이 아주 단순해진다:
//
//   explode : 깊이 5인 첫 잎 i 와 그 짝 i+1 을 터뜨린다. "가장 가까운 좌/우 숫자"가
//             트리 버전(tree_handler.rs)에서는 부모로 올라갔다 다시 내려가야 했지만
//             (add_leftmost/add_rightmost), 여기서는 그냥 **인접 인덱스** n[i-1],
//             n[i+2] 다. 부모 포인터(Weak)도, RefCell 빌림 씨름도 필요 없다.
//   split   : 10 이상 첫 잎을 두 잎(v/2, (v+1)/2)으로 쪼개 깊이를 +1 한다.
//   add     : 두 리스트를 이어붙이고 **모든 깊이 +1** 한 뒤 reduce. add() 가 입력을
//             건드리지 않으므로 트리 버전의 clone_tree() 같은 깊은 복사도 불필요하다.
//   magnitude: 같은 깊이의 인접 두 잎(= 형제)을 3*L+2*R 로 접기를 반복(스택).
//
// 같은 정답을 낸다 (단위 테스트로 검증: 숙제 합의 magnitude == 4140, part2 == 3993).
// 비교: 트리 버전은 super::tree_handler / super::day_18, 토큰 리스트 버전은
// super::animate (애니메이션 엔진) 참고.

#[allow(unused_imports)]
use log::info;
use std::fs::File;
use std::io::{BufRead, BufReader};

/// 한 스네일피시 수 = (값, 중첩 깊이) 잎들의 평탄 리스트. 브래킷은 깊이에 녹아 있다.
pub type Snail = Vec<(i32, u8)>;

/// 문자열을 (값, 깊이) 리스트로 파싱한다. '[' 로 깊이 +1, ']' 로 -1, 숫자를 만나면
/// 현재 깊이로 push. (입력은 한 자리지만 안전하게 여러 자리도 파싱한다.)
pub fn parse(s: &str) -> Snail {
    let mut out = Snail::new();
    let mut depth: i32 = 0;
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'[' => {
                depth += 1;
                i += 1;
            }
            b']' => {
                depth -= 1;
                i += 1;
            }
            b'0'..=b'9' => {
                let mut n = 0i32;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    n = n * 10 + (bytes[i] - b'0') as i32;
                    i += 1;
                }
                out.push((n, depth as u8));
            }
            _ => i += 1, // ',' 와 공백은 깊이 정보가 없으므로 건너뛴다
        }
    }
    out
}

/// (값, 깊이) 리스트를 다시 `[..]` 중첩 문자열로 복원한다. 같은 깊이의 인접 두 잎을
/// 형제로 묶기를 반복하는 스택 방식 — 깊이 수열은 트리를 유일하게 결정한다.
pub fn to_string(n: &Snail) -> String {
    let mut stack: Vec<(String, u8)> = Vec::new();
    for &(v, d) in n {
        stack.push((v.to_string(), d));
        while stack.len() >= 2 && stack[stack.len() - 1].1 == stack[stack.len() - 2].1 {
            let (sb, _) = stack.pop().unwrap();
            let (sa, d) = stack.pop().unwrap();
            stack.push((format!("[{},{}]", sa, sb), d - 1));
        }
    }
    stack.pop().map(|(s, _)| s).unwrap_or_default()
}

/// explode 한 번. 깊이 5 이상인 첫 잎 i 와 짝 i+1 을 터뜨리고 true, 없으면 false.
fn explode(n: &mut Snail) -> bool {
    let Some(i) = n.iter().position(|&(_, d)| d >= 5) else {
        return false;
    };
    let (lv, d) = n[i]; // 터지는 쌍의 왼쪽 값과 깊이
    let rv = n[i + 1].0; // 짝(오른쪽 형제)의 값
    if i > 0 {
        n[i - 1].0 += lv; // 가장 가까운 왼쪽 숫자 = 바로 앞 인덱스
    }
    if i + 2 < n.len() {
        n[i + 2].0 += rv; // 가장 가까운 오른쪽 숫자 = 바로 뒤 인덱스
    }
    n[i] = (0, d - 1); // 쌍을 0 한 잎으로 (깊이 한 단계 줄어듦)
    n.remove(i + 1); // 짝 제거
    true
}

/// split 한 번. 10 이상인 첫 잎을 두 잎으로 쪼개고 true, 없으면 false.
fn split(n: &mut Snail) -> bool {
    let Some(i) = n.iter().position(|&(v, _)| v >= 10) else {
        return false;
    };
    let (v, d) = n[i];
    n[i] = (v / 2, d + 1);
    n.insert(i + 1, ((v + 1) / 2, d + 1));
    true
}

/// explode 를 다 소진한 뒤에야 split — Day 18 의 reduce 규칙 그대로.
fn reduce(n: &mut Snail) {
    loop {
        if explode(n) {
            continue;
        }
        if split(n) {
            continue;
        }
        break;
    }
}

/// 두 수를 더한다: 이어붙여 모든 깊이 +1 하고 reduce. 입력은 변경하지 않는다.
pub fn add(a: &Snail, b: &Snail) -> Snail {
    let mut out: Snail = Vec::with_capacity(a.len() + b.len());
    out.extend(a.iter().map(|&(v, d)| (v, d + 1)));
    out.extend(b.iter().map(|&(v, d)| (v, d + 1)));
    reduce(&mut out);
    out
}

/// magnitude: 같은 깊이의 인접 형제를 3*L + 2*R 로 접기를 반복(스택).
pub fn magnitude(n: &Snail) -> i64 {
    let mut stack: Vec<(i64, u8)> = Vec::new();
    for &(v, d) in n {
        stack.push((v as i64, d));
        while stack.len() >= 2 && stack[stack.len() - 1].1 == stack[stack.len() - 2].1 {
            let (b, _) = stack.pop().unwrap();
            let (a, d) = stack.pop().unwrap();
            stack.push((3 * a + 2 * b, d - 1));
        }
    }
    stack[0].0
}

/// Part 1: 위에서 아래로 순서대로 모두 더한 합.
pub fn sum_all(list: &[Snail]) -> Snail {
    let mut acc = list[0].clone();
    for n in &list[1..] {
        acc = add(&acc, n);
    }
    acc
}

/// Part 2: 서로 다른 두 수를 더했을 때 나오는 최대 magnitude.
/// (트리 버전과 달리 add 가 입력을 안 건드려서 깊은 복사가 필요 없다.)
pub fn largest_pair_magnitude(list: &[Snail]) -> i64 {
    let mut best = 0;
    for i in 0..list.len() {
        for j in 0..list.len() {
            if i != j {
                best = best.max(magnitude(&add(&list[i], &list[j])));
            }
        }
    }
    best
}

fn handle_input(filename: &str) -> Vec<Snail> {
    let file = File::open(filename).expect("Couldn't open input file.");
    let buf = BufReader::new(file);
    buf.lines()
        .map(|line| line.unwrap())
        .filter(|line| !line.trim_start().starts_with('#'))
        .filter(|line| !line.trim().is_empty())
        .map(|line| parse(&line))
        .collect()
}

pub fn do_day_18_flat() {
    info!("===========================================================");
    info!("--- Day 18: Snailfish — flat (value, depth), no tree ---");
    info!("===========================================================");
    let filename = "input/day_18-sample-2.txt";
    let nums = handle_input(filename);
    if nums.is_empty() {
        info!("No input to process");
        return;
    }
    let total = sum_all(&nums);
    info!("final sum : {}", to_string(&total));
    info!("Part 1 magnitude        : {}", magnitude(&total)); // 4140 (homework)
    info!("Part 2 largest pair mag : {}", largest_pair_magnitude(&nums)); // 3993
}

#[cfg(test)]
mod tests {
    use super::*;

    fn explode_once(s: &str) -> String {
        let mut v = parse(s);
        explode(&mut v);
        to_string(&v)
    }

    #[test]
    fn parse_roundtrips() {
        for s in ["[[[[0,7],4],[15,[0,13]]],[1,1]]", "[[[[4,3],4],4],[7,[[8,4],9]]]", "9"] {
            assert_eq!(to_string(&parse(s)), s);
        }
    }

    #[test]
    fn explode_examples() {
        assert_eq!(explode_once("[[[[[9,8],1],2],3],4]"), "[[[[0,9],2],3],4]");
        assert_eq!(explode_once("[7,[6,[5,[4,[3,2]]]]]"), "[7,[6,[5,[7,0]]]]");
        assert_eq!(explode_once("[[6,[5,[4,[3,2]]]],1]"), "[[6,[5,[7,0]]],3]");
        assert_eq!(
            explode_once("[[3,[2,[1,[7,3]]]],[6,[5,[4,[3,2]]]]]"),
            "[[3,[2,[8,0]]],[9,[5,[4,[3,2]]]]]"
        );
        assert_eq!(
            explode_once("[[3,[2,[8,0]]],[9,[5,[4,[3,2]]]]]"),
            "[[3,[2,[8,0]]],[9,[5,[7,0]]]]"
        );
    }

    #[test]
    fn add_reduces_to_known_result() {
        let sum = add(&parse("[[[[4,3],4],4],[7,[[8,4],9]]]"), &parse("[1,1]"));
        assert_eq!(to_string(&sum), "[[[[0,7],4],[[7,8],[6,0]]],[8,1]]");
    }

    #[test]
    fn magnitude_examples() {
        let cases = [
            ("[[1,2],[[3,4],5]]", 143),
            ("[[[[0,7],4],[[7,8],[6,0]]],[8,1]]", 1384),
            ("[[[[1,1],[2,2]],[3,3]],[4,4]]", 445),
            ("[[[[3,0],[5,3]],[4,4]],[5,5]]", 791),
            ("[[[[5,0],[7,4]],[5,5]],[6,6]]", 1137),
            ("[[[[8,7],[7,7]],[[8,6],[7,7]]],[[[0,7],[6,6]],[8,7]]]", 3488),
        ];
        for (s, want) in cases {
            assert_eq!(magnitude(&parse(s)), want, "magnitude of {s}");
        }
    }

    fn homework() -> Vec<Snail> {
        [
            "[[[0,[5,8]],[[1,7],[9,6]]],[[4,[1,2]],[[1,4],2]]]",
            "[[[5,[2,8]],4],[5,[[9,9],0]]]",
            "[6,[[[6,2],[5,6]],[[7,6],[4,7]]]]",
            "[[[6,[0,7]],[0,9]],[4,[9,[9,0]]]]",
            "[[[7,[6,4]],[3,[1,3]]],[[[5,5],1],9]]",
            "[[6,[[7,3],[3,2]]],[[[3,8],[5,7]],4]]",
            "[[[[5,4],[7,7]],8],[[8,3],8]]",
            "[[9,3],[[9,9],[6,[4,9]]]]",
            "[[2,[[7,7],7]],[[5,8],[[9,3],[0,2]]]]",
            "[[[[5,2],5],[8,[3,7]]],[[5,[7,5]],[4,4]]]",
        ]
        .iter()
        .map(|s| parse(s))
        .collect()
    }

    #[test]
    fn full_homework_sum_magnitude() {
        assert_eq!(magnitude(&sum_all(&homework())), 4140);
    }

    #[test]
    fn part2_largest_pair_magnitude() {
        assert_eq!(largest_pair_magnitude(&homework()), 3993);
    }
}
