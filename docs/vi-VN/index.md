---
title: ARGVUS TODO
description: Trình quản lý công việc cục bộ cho máy tính Linux, chạy trong cửa sổ hoặc trong terminal.
---

# ARGVUS TODO

ARGVUS TODO lưu các dự án, phần và công việc của bạn trên máy tính của bạn. Ứng dụng có một cửa sổ (GTK 4) và một giao diện terminal (Ratatui), cả hai cùng hiển thị một bộ dữ liệu. Không có dữ liệu nào được gửi tới máy chủ.

ARGVUS TODO là một dự án độc lập. Ứng dụng hoạt động mà không cần máy tính ARGVUS. Khi gói `argvus` được cài đặt, lệnh `argvus todo` cũng sẽ khởi chạy ứng dụng này.

```bash
argvus-todo                 # cửa sổ, hoặc giao diện terminal khi không có màn hình
argvus-todo --gui           # cửa sổ
argvus-todo --tui           # giao diện terminal
argvus-todo quick-add       # lớp phủ nhỏ để thêm một công việc
```

## Cách tổ chức

Công việc của bạn được sắp xếp theo ba cấp:

- **Dự án**: nhóm lớn nhất, ví dụ "Nhà" hoặc "Trang web".
- **Phần**: một danh sách trong dự án, ví dụ "Tiếp theo" hoặc "Đang chờ".
- **Công việc**: một mục có tiêu đề (tối đa 500 ký tự) và mô tả tùy chọn (tối đa 10000 ký tự, cho phép xuống dòng).

Tên dự án và phần tối đa 120 ký tự. Tiêu đề và tên được cắt bỏ khoảng trắng ở đầu và cuối, không được để trống và không được chứa ký tự điều khiển. Mô tả cũng được cắt bỏ khoảng trắng; mô tả trống sẽ bị xóa.

## Hoàn thành và xóa

**Hoàn thành** một công việc có thể hoàn tác. Công việc đã hoàn thành chuyển sang khu vực **Đã hoàn thành (n)** ở cuối phần của nó. Công việc giữ nguyên vị trí ban đầu, nên khi khôi phục nó sẽ quay lại đúng chỗ. Nhấn **Dấu cách** (hoặc dùng menu của công việc) để hoàn thành hoặc khôi phục. Khu vực Đã hoàn thành có thể mở rộng hoặc thu gọn. Phần Cài đặt quyết định khu vực này có mở sẵn khi khởi động hay không.

**Xóa** là vĩnh viễn và tách biệt với việc hoàn thành. ARGVUS TODO luôn hỏi xác nhận trước và đặt tiêu điểm vào **Hủy**. Xóa một dự án cũng xóa các phần và công việc của dự án đó. Xóa một phần cũng xóa các công việc của phần đó. Hộp xác nhận hiển thị số phần và công việc sẽ bị xóa.

## Tìm kiếm

Nhấn **/** trong cửa sổ hoặc giao diện terminal để chuyển tới thanh tìm kiếm phía trên các phần. Thanh này lọc các phần và công việc của dự án đang mở khi bạn gõ; không tìm trong dự án khác.

- Không phân biệt chữ hoa, chữ thường và dấu: `secao` tìm được «Seção». Chỉ cần một phần của từ. Với nhiều từ, tất cả phải được tìm thấy, theo thứ tự bất kỳ, mỗi từ nằm trong tên phần, tiêu đề công việc hoặc mô tả công việc.
- Phần được tìm thấy theo tên sẽ hiện tất cả công việc của nó. Nếu không, chỉ các công việc khớp mới hiện dưới phần của nó. Công việc đã hoàn thành và công việc trong phần đang thu gọn cũng được tìm thấy; trạng thái thu gọn đã lưu không thay đổi. Số đếm và tiến độ vẫn hiện tổng của dự án.
- **Enter** hoặc **Xuống** chuyển tới kết quả, **Esc** xóa tìm kiếm. Nhấn **/** lần nữa sẽ chọn văn bản, nên gõ sẽ thay thế nó.
- Trong khi tìm kiếm, hoàn thành, sửa và xóa vẫn hoạt động bình thường; thu gọn phần và di chuyển mục bị tắt. Tạo dự án, phần hoặc công việc sẽ kết thúc tìm kiếm. Đổi dự án giữ nguyên văn bản và tìm trong dự án mới.
- Thanh tìm kiếm không hiện khi dự án không có phần nào.

## Cửa sổ

Cửa sổ mở với kích thước `1380 × 840`, bằng kích thước của ARGVUS Control Center; trong ARGVUS, cửa sổ nổi và được căn giữa trên màn hình. Cửa sổ có một thanh bên với danh sách **Dự án**, hiển thị số công việc chưa xong của từng dự án, và các mục **Dự án mới** (p), **Sao lưu và xuất** (b) và **Cài đặt** (,). Bảng bên phải bắt đầu bằng tên và tóm tắt (công việc chưa xong, đã hoàn thành và tổng số) của dự án đang chọn. Mỗi phần hiển thị tên cùng số công việc chưa xong và đã hoàn thành. Nút **+** trên tiêu đề phần thêm công việc vào phần đó (**n** làm điều tương tự ở phần hiện tại). Biểu tượng bút chì bên cạnh **+** đổi tên phần (giống **e** hoặc **F2**). Bảng cũng hiển thị khu vực Đã hoàn thành và **Thêm phần**.

Nhấp vào bất kỳ đâu trên tiêu đề phần, hoặc nhấn Enter khi tiêu đề đang được chọn, để thu gọn hoặc mở rộng phần. Mũi tên ở đầu tiêu đề chỉ thể hiện trạng thái: chỉ xuống khi phần đang mở rộng, chỉ sang bên khi phần đã thu gọn, và xoay trong chốc lát khi trạng thái thay đổi. Menu hành động của phần vẫn có mục **Thu gọn phần** hoặc **Mở rộng phần**. Phần đã thu gọn chỉ hiển thị tiêu đề; các công việc, dòng **Thêm công việc** và khu vực Đã hoàn thành của phần bị ẩn. Nút **Thu gọn tất cả** hoặc **Mở rộng tất cả** trên tiêu đề dự án (Shift+C) thực hiện cùng thao tác cho mọi phần của dự án: nếu có phần đang mở thì tất cả sẽ thu gọn; nếu tất cả đã thu gọn thì tất cả sẽ mở rộng. Trạng thái được lưu trong cơ sở dữ liệu, nên giao diện terminal và cửa sổ hiển thị cùng một trạng thái.

Phím tắt trong cửa sổ, khi không có ô văn bản nào đang có tiêu điểm:

| Phím | Hành động |
|---|---|
| Trái / Phải | Chuyển giữa thanh bên và bảng |
| Lên / Xuống | Di chuyển vùng chọn |
| / | Chuyển tới thanh tìm kiếm |
| Dấu cách | Hoàn thành hoặc khôi phục công việc đã chọn |
| n | Công việc mới (trên bảng) hoặc dự án mới (trên thanh bên) |
| s | Phần mới |
| p | Dự án mới |
| e, E hoặc F2 | Sửa mục đã chọn |
| d hoặc Delete | Xóa mục đã chọn (sau khi xác nhận) |
| Alt + Lên / Xuống | Di chuyển mục đã chọn lên hoặc xuống |
| b | Sao lưu và xuất |
| Dấu phẩy | Cài đặt |
| c | Thu gọn hoặc mở rộng phần của dòng đã chọn |
| Shift + C | Thu gọn hoặc mở rộng tất cả các phần của dự án (phím Shift quyết định, không phải Caps Lock) |
| Esc | Xóa tìm kiếm đang bật trước; nếu không, quay lại, hoặc đóng cửa sổ khi đang ở thanh bên |

Trong trình soạn thảo, Tab chuyển sang ô tiếp theo, **Ctrl+S** hoặc **Ctrl+Enter** lưu, và Esc hủy. **Ctrl+P** chuyển giữa thẻ **Viết** và **Xem trước** của mô tả công việc. Trên trang sao lưu, **c** tạo bản sao lưu và **x** xuất JSON.

ARGVUS TODO kiểm tra cơ sở dữ liệu mỗi giây. Khi một công việc thay đổi trong giao diện terminal hoặc qua dòng lệnh, cửa sổ tự cập nhật.

Dưới tiêu đề của mỗi công việc, bảng hiển thị mô tả đã định dạng Markdown, tối đa bốn dòng; toàn bộ nội dung nằm trong chú thích. Mô tả có hai thẻ, **Viết** và **Xem trước**, nằm cạnh nhãn Mô tả; mỗi lần chỉ hiện một thẻ, chiếm toàn bộ chiều rộng. Trình soạn thảo mở ở thẻ **Viết**, gồm ô nhập văn bản và bên dưới là một dòng liệt kê cú pháp Markdown. Thẻ **Xem trước** hiển thị văn bản đã định dạng. Hỗ trợ: tiêu đề, **đậm**, *nghiêng*, ~~gạch ngang~~, `mã nội dòng`, khối mã, danh sách gạch đầu dòng, đánh số và lồng nhau, danh sách công việc `[x]`, trích dẫn, đường kẻ ngang và liên kết. Chỉ liên kết `http`, `https` và `mailto` là bấm được; HTML thô hiển thị dưới dạng văn bản. Mô tả được lưu đúng như bạn đã gõ.

Phím chết và phím Compose tạo chữ có dấu trong các ô văn bản của cửa sổ và lớp phủ thêm nhanh (ví dụ ´ rồi a cho á), ngay cả khi không có bộ gõ. Giao diện terminal cũng nhận các phím này, kể cả khi mở từ trình khởi chạy (cần gói `argvus` đã cập nhật).

## Thêm nhanh

`argvus-todo quick-add` mở một lớp phủ nhỏ để thêm một công việc. Nhập tiêu đề, chọn phần trong danh sách có thể lọc (hiển thị dạng "Dự án › Phần"), rồi nhấn Enter. Sau khi thêm, lớp phủ đóng lại. Lên và Xuống chọn phần, Tab chuyển sang ô tiếp theo, và Esc đóng lớp phủ. Mục trên máy tính cũng có hành động **Thêm nhanh**. Trên trình tổng hợp Wayland hỗ trợ layer-shell, nó hiển thị như một lớp phủ; nếu không, nó là một cửa sổ thông thường nhỏ.

## Giao diện terminal

Khởi chạy bằng `argvus-todo --tui`. Kích thước tối thiểu là 60 cột × 18 dòng.

Các phần hiển thị ▾ khi mở rộng và ▸ khi thu gọn. `c` thu gọn hoặc mở rộng phần của dòng đã chọn, `Shift+C` làm điều này với tất cả các phần của dự án; Enter trên tiêu đề của một phần cũng thu gọn hoặc mở rộng phần đó. Phần đã thu gọn chỉ hiển thị tiêu đề. `e` hoặc F2 trên tiêu đề phần sẽ đổi tên phần. Bảng hiển thị số công việc đang chờ và đã hoàn thành của từng phần, và dưới tiêu đề mỗi công việc là dòng đầu tiên của mô tả, không có ký hiệu Markdown. Ngoài trình soạn công việc, giao diện terminal không bao giờ chiếm chuột: ở mọi trang khác, chính terminal giữ con trỏ, vùng chọn, sao chép và dán bằng nút phải; giao diện không có điều khiển bằng chuột.

`v` trên một công việc mở mô tả đã định dạng trong cửa sổ bật lên chỉ đọc; công việc không có mô tả sẽ hiện thông báo "Công việc này không có mô tả.". Trong cửa sổ, ↑↓ / j k, PgUp / PgDn và Home / End cuộn nội dung, Enter mở trình soạn công việc, còn Esc, q hoặc v đóng cửa sổ.

Enter trên một công việc mở trình soạn công việc, một trang có trường Tiêu đề và trường Mô tả. Mô tả có hai thẻ, **Viết** (nội dung) và **Xem trước** (Markdown đã định dạng), và dòng cú pháp Markdown hiển thị bên dưới. `n` trên bảng và dòng thêm công việc mở cùng trang đó ở trạng thái trống. Tab chuyển giữa tiêu đề và mô tả, Ctrl+P chuyển giữa Viết và Xem trước, và trong Xem trước ↑↓ / j k, PgUp / PgDn và Home / End cuộn nội dung. Ctrl+S lưu, Enter trong trường tiêu đề cũng lưu, còn Esc hủy. Tiêu đề là bắt buộc: lưu khi thiếu tiêu đề sẽ hiện lỗi và trang vẫn mở.

Trình soạn công việc chiếm toàn bộ chiều rộng và các trường của nó không có viền bên, nên vùng chọn bằng chuột khi giữ Shift của terminal chỉ sao chép văn bản, không có viền, lề hay khoảng trắng cuối dòng. Đoạn văn dài bị ngắt thành nhiều dòng trên màn hình sẽ được sao chép với một dấu xuống dòng ở cuối mỗi dòng trong vùng chọn đó, còn vùng chọn bằng chuột trong giao diện thì không có dấu xuống dòng; để sao chép chính xác, chọn bằng Shift và phím mũi tên (hoặc Ctrl+A) rồi nhấn Ctrl+C. Trong trường Mô tả (thẻ **Viết**), ↑ và ↓ di chuyển qua các dòng như hiển thị trên màn hình, kể cả các dòng của đoạn văn dài được ngắt theo chiều rộng khung, và giữ nguyên cột; ở dòng đầu, ↑ đưa con trỏ về đầu văn bản, ở dòng cuối, ↓ đưa về cuối văn bản. Home và End đưa về đầu và cuối dòng, **Ctrl+Home** và **Ctrl+End** đưa về đầu và cuối văn bản. Shift cùng phím mũi tên, Home hoặc End chọn văn bản trong tiêu đề và mô tả, còn **Ctrl+A** chọn toàn bộ trường. Gõ hoặc dán sẽ thay thế phần đã chọn, còn Backspace hoặc Delete xóa phần đó. **Ctrl+Z** hoàn tác thay đổi cuối cùng trong tiêu đề hoặc mô tả, mỗi lần một từ hoặc một chuỗi xóa (tối đa 100 bước mỗi trường), còn **Ctrl+Y** làm lại. **Ctrl+C** sao chép phần đã chọn, hoặc toàn bộ trường nếu chưa chọn gì (trong Xem trước, vùng chọn không có ký hiệu Markdown; không chọn gì thì mô tả đúng như đã viết, kèm Markdown), và dòng trạng thái hiện "Đã sao chép vào bảng nhớ tạm". **Ctrl+V** dán bảng nhớ tạm vào tiêu đề, mô tả và các cửa sổ đổi tên; trên Wayland nội dung được đọc bằng `wl-paste` (gói `wl-clipboard`), nếu không đọc được thì dòng trạng thái gợi ý dán bằng **Ctrl+Shift+V**, tức chức năng dán của chính terminal. Trên Wayland, việc sao chép dùng `wl-copy` (cùng gói); nếu không thì dùng chuỗi escape clipboard của terminal (OSC 52). Trong terminal ARGVUS (kitty), văn bản do chính terminal chọn bằng chuột được tự động sao chép, và **Ctrl+Shift+C** cũng sao chép.

Trong trình soạn công việc, kéo bằng nút chuột trái chỉ chọn văn bản trong tiêu đề hoặc mô tả (Viết hoặc Xem trước), không chọn phần còn lại của trang; cả hai ký tự ở hai đầu đều nằm trong vùng chọn. Chỉ nhấp chuột sẽ đưa bàn phím và con trỏ đến đó, không sao chép gì. Khi thả nút, vùng chọn được sao chép một lần và dòng trạng thái hiện "Đã sao chép vào bảng nhớ tạm". Nếu khi kéo, con trỏ nằm ở dòng đầu hoặc dòng cuối của mô tả, hoặc ở ngoài khung, văn bản cuộn từng dòng và vùng chọn mở rộng cho đến đầu hoặc cuối văn bản. Con lăn chuột cuộn mô tả ba dòng mỗi lần; khi đang kéo, nó cũng mở rộng vùng chọn. Con trỏ giữ nguyên vị trí, phím tiếp theo sẽ đưa khung nhìn về lại con trỏ. Trong Viết và tiêu đề, vùng chọn bằng chuột giống như Shift với phím mũi tên: gõ sẽ thay thế, Backspace/Delete sẽ xóa, Ctrl+C sẽ sao chép. Trong Xem trước, vùng chọn được sao chép như hiển thị: văn bản định dạng, mỗi dòng màn hình một dòng, không có ký hiệu Markdown. Nút chuột phải dán bảng nhớ tạm vào trường đang dùng, giống Ctrl+V. Khi giữ Shift, chuột trả lại cho terminal: vùng chọn của terminal đánh dấu nguyên các dòng màn hình, nhấp đúp chọn một từ, nút giữa hoạt động như trong terminal. Vùng chọn này vẫn chỉ sao chép văn bản, vì các trường không có viền bên; do đó đoạn văn bị ngắt dòng sẽ có một dấu xuống dòng ở mỗi dòng màn hình.

| Phím | Hành động |
|---|---|
| Lên / Xuống, j / k | Di chuyển lựa chọn |
| / | Chuyển tới thanh tìm kiếm |
| Home / End | Đến dòng đầu hoặc dòng cuối |
| Tab, Trái / Phải | Chuyển giữa danh sách dự án và bảng |
| Enter | Mở dự án; trên tiêu đề phần thì thu gọn hoặc mở rộng; trên công việc thì mở trình soạn công việc |
| Space | Hoàn thành hoặc khôi phục công việc đã chọn |
| n | Công việc mới (trên bảng) hoặc dự án mới (trong danh sách dự án) |
| s | Phần mới |
| p | Dự án mới |
| e hoặc F2 | Đổi tên dự án hoặc phần |
| v | Xem mô tả đã định dạng (cửa sổ: ↑↓ / j k cuộn, PgUp / PgDn, Home / End; Enter sửa, Esc, q hoặc v đóng) |
| c | Thu gọn hoặc mở rộng phần của dòng đã chọn |
| Shift+C | Thu gọn hoặc mở rộng tất cả các phần của dự án |
| d hoặc Delete | Xóa mục đã chọn (sau khi xác nhận) |
| K / J hoặc Alt + Lên / Xuống | Di chuyển mục đã chọn lên hoặc xuống |
| b | Sao lưu (c tạo bản sao lưu, x xuất JSON) |
| Dấu phẩy | Cài đặt |
| ? | Trợ giúp |
| Esc | Xóa tìm kiếm đang bật trước; nếu không, quay lại, hoặc thoát từ danh sách dự án |
| q | Thoát (Ctrl+C cũng thoát) |

Caps Lock không thay đổi các phím này trong terminal hỗ trợ giao thức bàn phím kitty (kitty có hỗ trợ); giao diện bật giao thức này khi không có trường nhập văn bản nào đang nhận bàn phím. Ở terminal khác, Caps Lock gửi chữ hoa và hoạt động như Shift: khi Caps Lock bật, `c` hoạt động như `Shift+C`.

## Chọn giao diện

Lệnh `argvus-todo` không có cờ sẽ chọn giao diện theo thứ tự sau:

1. Cờ `--gui` hoặc `--tui`.
2. Khi đã cài ARGVUS: lựa chọn trong Trung tâm điều khiển ARGVUS (xem bên dưới).
3. Khi không có ARGVUS: cài đặt `interface` trong `config.toml`.
4. Cửa sổ, khi có màn hình (`WAYLAND_DISPLAY` hoặc `DISPLAY`); nếu không thì giao diện terminal.

Khi đã cài ARGVUS, lựa chọn là của Trung tâm điều khiển ARGVUS: Diện mạo → Kiểu ứng dụng → Giao diện ứng dụng → ARGVUS TODO (hoặc `argvus control-center appearance todo`). Cài đặt **Giao diện mở mặc định** thay đổi cùng giá trị đó và hiển thị «Dùng chung với Trung tâm điều khiển ARGVUS». Nếu ARGVUS từ chối giá trị, ứng dụng hiển thị lỗi và giữ lựa chọn trước đó. Ở chế độ Cửa sổ nổi của ARGVUS, cửa sổ sẽ mở thay vì giao diện terminal.

Khi giao diện terminal được khởi chạy bên ngoài một terminal, ví dụ từ menu ứng dụng, ARGVUS TODO mở một cửa sổ terminal cho nó thông qua `argvus tui-terminal`. Điều này cần gói `argvus`.

## Chỉ một phiên bản

Mỗi cửa sổ và giao diện terminal chỉ mở một bản. Khi khởi chạy lại, bản đang mở sẽ được đưa lên trước thay vì mở thêm bản thứ hai.

- `argvus-todo --gui` đưa cửa sổ đang mở lên trước; dưới Hyprland, còn chuyển tới không gian làm việc của cửa sổ đó.
- `argvus-todo --tui` chạy bên trong terminal thì chạy trong terminal đó và không được kiểm tra. Khi khởi chạy từ bên ngoài terminal (ví dụ từ menu ứng dụng), nếu đã có cửa sổ terminal đang mở thì nó được đưa lên trước; điều này chỉ áp dụng dưới Hyprland.
- Ngoài Hyprland, việc khởi chạy giao diện terminal không được đối chiếu với cửa sổ đang mở. Tệp khóa `argvus-todo-tui.lock` trong `$XDG_RUNTIME_DIR` chỉ ngăn hai lần khởi chạy cùng lúc.
- Không có tùy chọn, khi cửa sổ được chọn, `argvus-todo` hoạt động giống `--gui`: đưa cửa sổ đang mở lên trước và, trên Hyprland, chuyển sang workspace của cửa sổ đó.
- Thêm nhanh (`argvus-todo quick-add`) là riêng biệt và không bị ảnh hưởng.

## Cài đặt

Mở Cài đặt bằng phím dấu phẩy hoặc từ thanh bên. Cài đặt chỉ được lưu vào `config.toml` khi bạn lưu chúng:

- **Giao diện**: `gui` hoặc `tui`, dùng khi không có cờ nào được truyền vào.
- **Hiển thị mục đã hoàn thành**: khu vực Đã hoàn thành có mở sẵn khi khởi động hay không.

Trang cài đặt cũng hiển thị thư mục dữ liệu, kèm một nút để mở thư mục đó.

## Dữ liệu của bạn nằm ở đâu

Mọi thứ được lưu trong một thư mục:

```text
~/.config/argvus/todo/        (hoặc $XDG_CONFIG_HOME/argvus/todo/)
├── config.toml               cài đặt, chỉ được ghi khi bạn lưu
├── data/argvus-todo.db       các dự án, phần và công việc của bạn
├── backups/sqlite/           bản sao lưu SQLite
├── backups/json/             bản xuất JSON được tạo mặc định
└── exports/                  thư mục gợi ý để xuất dữ liệu
```

Các thư mục chỉ có bạn mới đọc được, và các tệp chỉ thuộc về người dùng của bạn. Dữ liệu không lưu đường dẫn trên máy của bạn, nên thư mục có thể được sao chép nguyên vẹn.

## Sao lưu

Có thể tạo bản sao lưu trong cửa sổ (**Sao lưu và xuất**, rồi **Tạo bản sao lưu**), trong giao diện terminal (**b**, rồi **c**), hoặc bằng dòng lệnh:

```bash
argvus-todo backup                 # tạo bản sao lưu ngay bây giờ
argvus-todo backups                # liệt kê bản sao lưu, mới nhất trước
argvus-todo backups --json         # cùng danh sách dưới dạng JSON
argvus-todo verify FILE            # kiểm tra một bản sao lưu và đếm nội dung
```

Bản sao lưu là một tệp SQLite đầy đủ, có tên như `argvus-todo-2026-12-15_22-30-00.db`. Nó vẫn nhất quán ngay cả khi ứng dụng đang được sử dụng. Bản sao lưu không bao giờ tự động bị xóa: hãy tự xóa các tệp cũ khi bạn không cần chúng nữa.

### Khôi phục

```bash
argvus-todo restore FILE
```

Khôi phục kiểm tra tệp trước. Sau đó, dữ liệu hiện tại được lưu thành một bản sao lưu an toàn tên `argvus-todo-before-restore-….db` trong `backups/sqlite/`, các bản sao lưu cũ được cập nhật lên định dạng hiện tại, và dữ liệu được thay thế. Các cửa sổ và giao diện terminal đang mở sẽ hiển thị dữ liệu đã khôi phục. Nếu không có `--yes`, lệnh sẽ hỏi xác nhận trong terminal và không chạy khi không có terminal.

Cùng chức năng khôi phục có sẵn trong các giao diện. Trong cửa sổ, mở **Sao lưu và xuất** (`b`): danh sách hiển thị mọi bản sao lưu, chọn một bản sẽ hỏi xác nhận trước khi khôi phục. **Khôi phục từ tệp…** mở hộp chọn tệp. Trong giao diện terminal, nhấn `b`, chọn một bản bằng Enter, hoặc chọn **Khôi phục từ tệp…** để nhập đường dẫn. Hộp xác nhận đặt tiêu điểm trước vào **Hủy**.

## Xuất và nhập JSON

Xuất ghi toàn bộ dự án, phần và công việc, cùng thứ tự, trạng thái hoàn thành và ngày tháng, vào một tệp JSON có thể đọc mà không cần ARGVUS TODO:

```bash
argvus-todo export-json                 # vào backups/json/
argvus-todo export-json ~/todo.json     # vào đường dẫn bạn chọn
```

Bạn cũng có thể chọn **Xuất JSON** trên trang sao lưu của cửa sổ (x trong giao diện terminal).

```bash
argvus-todo import-json FILE            # hỏi xác nhận
argvus-todo import-json FILE --yes      # nhập mà không hỏi
```

Nhập **thay thế toàn bộ dữ liệu** bằng nội dung của tệp. Tệp được kiểm tra đầy đủ trước; nếu không hợp lệ, không có gì thay đổi. Mỗi phần có một trường `"collapsed"` (`true` hoặc `false`). Phiên bản định dạng vẫn là 1: tệp không có trường này được nhập với mọi phần mở rộng, và các bản phát hành cũ bỏ qua trường này. Nếu hợp lệ, dữ liệu hiện tại được lưu trước thành bản sao lưu an toàn tên `argvus-todo-before-import-….db` trong `backups/sqlite/`.

Cửa sổ và giao diện terminal cũng xuất và nhập được. Trên trang **Sao lưu và xuất**, **Xuất JSON** lưu tệp vào thư mục mặc định, **Xuất JSON tới…** hỏi nơi lưu (hộp chọn tệp trong cửa sổ, đường dẫn trong giao diện terminal), và **Nhập JSON…** thay thế toàn bộ dữ liệu bằng tệp đã chọn sau khi xác nhận. Tiêu điểm ban đầu ở **Hủy**.

## Chuyển sang máy tính khác

Sao chép thư mục `~/.config/argvus/todo/` vào cùng vị trí trên máy tính kia, hoặc chỉ sao chép `backups/json/` hay một tệp xuất rồi dùng `import-json` ở đó. Bản sao này hoạt động trên một bản cài đặt Linux khác, và một kho dotfiles có thể mang nó đi cùng các cấu hình khác của bạn.

## Cơ sở dữ liệu bị hỏng

Nếu `data/argvus-todo.db` bị hỏng, hoặc không phải là cơ sở dữ liệu của ARGVUS TODO, các giao diện sẽ hiển thị một gợi ý. Để khôi phục, hãy chạy:

```bash
argvus-todo restore FILE
```

Tệp bị hỏng không bị xóa. Nó được đổi tên thành `argvus-todo.db.damaged.<time>` nằm cạnh cơ sở dữ liệu, và bản sao lưu được khôi phục vào một cơ sở dữ liệu mới.

## Tham chiếu dòng lệnh

| Lệnh | Mục đích |
|---|---|
| `argvus-todo` | Mở giao diện được chọn bằng cờ hoặc cài đặt |
| `argvus-todo --gui`, `--tui` | Mở cửa sổ hoặc giao diện terminal |
| `argvus-todo quick-add` | Mở lớp phủ thêm nhanh |
| `argvus-todo backup` | Tạo bản sao lưu SQLite |
| `argvus-todo backups [--json]` | Liệt kê các bản sao lưu |
| `argvus-todo verify FILE` | Kiểm tra một bản sao lưu SQLite |
| `argvus-todo restore FILE [--yes]` | Thay thế dữ liệu bằng một bản sao lưu |
| `argvus-todo export-json [PATH]` | Xuất ra JSON |
| `argvus-todo import-json FILE [--yes]` | Thay thế dữ liệu bằng một bản xuất JSON |
| `argvus-todo --help`, `--version` | Trợ giúp và phiên bản |

Lệnh `argvus todo` chạy các lệnh tương tự khi gói `argvus` được cài đặt.
