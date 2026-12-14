// A Wayland screen that nobody sees, for the tests: it takes what is drawn and asks for the next picture 60 times a second.
// The old shell is offered because Qt 5.6 knows no newer one. The pictures are taken inside the home screen itself.
#include <stdio.h>
#include <stdlib.h>
#include <time.h>
#include <wayland-server.h>

enum { WIDTH = 1032, HEIGHT = 2272, HERTZ = 60 };

struct surface {
    struct wl_resource *pending, *shown;
    struct wl_listener gone;
};

static struct wl_list waiting; // frame callbacks
static struct wl_event_source *tick;

static void destroy(struct wl_client *c, struct wl_resource *r)
{
    (void)c;
    wl_resource_destroy(r);
}
static void nothing() {}

static void buffer_gone(struct wl_listener *l, void *data)
{
    struct surface *s = wl_container_of(l, s, gone);
    (void)data;
    s->pending = NULL;
    wl_list_remove(&l->link);
    wl_list_init(&l->link);
}

static void attach(struct wl_client *c, struct wl_resource *r, struct wl_resource *buffer, int32_t x, int32_t y)
{
    struct surface *s = wl_resource_get_user_data(r);
    (void)c, (void)x, (void)y;
    wl_list_remove(&s->gone.link);
    wl_list_init(&s->gone.link);
    s->pending = buffer;
    if (buffer)
        wl_resource_add_destroy_listener(buffer, &s->gone);
}

static void unlink_callback(struct wl_resource *r) { wl_list_remove(wl_resource_get_link(r)); }

static void frame(struct wl_client *c, struct wl_resource *r, uint32_t id)
{
    struct wl_resource *callback = wl_resource_create(c, &wl_callback_interface, 1, id);
    (void)r;
    wl_resource_set_implementation(callback, NULL, NULL, unlink_callback);
    wl_list_insert(waiting.prev, wl_resource_get_link(callback));
}

static void commit(struct wl_client *c, struct wl_resource *r)
{
    struct surface *s = wl_resource_get_user_data(r);
    (void)c;
    if (!s->pending)
        return;
    wl_buffer_send_release(s->pending); // nobody looks at it
    wl_list_remove(&s->gone.link);
    wl_list_init(&s->gone.link);
    s->pending = NULL;
}

static const struct wl_surface_interface surface_calls = {
    .destroy = destroy, .attach = attach, .damage = (void *)nothing, .frame = frame, .set_opaque_region = (void *)nothing,
    .set_input_region = (void *)nothing, .commit = commit, .set_buffer_transform = (void *)nothing, .set_buffer_scale = (void *)nothing,
};
static void free_surface(struct wl_resource *r)
{
    struct surface *s = wl_resource_get_user_data(r);
    wl_list_remove(&s->gone.link);
    free(s);
}
static void create_surface(struct wl_client *c, struct wl_resource *r, uint32_t id)
{
    struct surface *s = calloc(1, sizeof *s);
    struct wl_resource *made = wl_resource_create(c, &wl_surface_interface, wl_resource_get_version(r), id);
    if (!s || !made)
        abort();
    s->gone.notify = buffer_gone;
    wl_list_init(&s->gone.link);
    wl_resource_set_implementation(made, &surface_calls, s, free_surface);
}
static const struct wl_region_interface region_calls = {.destroy = destroy, .add = (void *)nothing, .subtract = (void *)nothing};
static void create_region(struct wl_client *c, struct wl_resource *r, uint32_t id)
{
    (void)r;
    wl_resource_set_implementation(wl_resource_create(c, &wl_region_interface, 1, id), &region_calls, NULL, NULL);
}
static const struct wl_compositor_interface compositor_calls = {.create_surface = create_surface, .create_region = create_region};

static void full(struct wl_client *c, struct wl_resource *r)
{
    (void)c;
    wl_shell_surface_send_configure(r, 0, WIDTH, HEIGHT);
}
static const struct wl_shell_surface_interface shell_surface_calls = {
    .pong = (void *)nothing, .move = (void *)nothing, .resize = (void *)nothing, .set_toplevel = (void *)full, .set_transient = (void *)nothing,
    .set_fullscreen = (void *)full, .set_popup = (void *)nothing, .set_maximized = (void *)full, .set_title = (void *)nothing, .set_class = (void *)nothing,
};
static void get_shell_surface(struct wl_client *c, struct wl_resource *r, uint32_t id, struct wl_resource *surface)
{
    (void)r, (void)surface;
    wl_resource_set_implementation(wl_resource_create(c, &wl_shell_surface_interface, 1, id), &shell_surface_calls, NULL, NULL);
}
static const struct wl_shell_interface shell_calls = {.get_shell_surface = get_shell_surface};

static void bind_compositor(struct wl_client *c, void *d, uint32_t version, uint32_t id)
{
    wl_resource_set_implementation(wl_resource_create(c, &wl_compositor_interface, (int)version, id), &compositor_calls, d, NULL);
}
static void bind_shell(struct wl_client *c, void *d, uint32_t version, uint32_t id)
{
    wl_resource_set_implementation(wl_resource_create(c, &wl_shell_interface, (int)version, id), &shell_calls, d, NULL);
}
static void bind_output(struct wl_client *c, void *d, uint32_t version, uint32_t id)
{
    struct wl_resource *r = wl_resource_create(c, &wl_output_interface, (int)version, id);
    (void)d;
    wl_output_send_geometry(r, 0, 0, 65, 143, WL_OUTPUT_SUBPIXEL_UNKNOWN, "Test", "Screen", WL_OUTPUT_TRANSFORM_NORMAL);
    wl_output_send_mode(r, WL_OUTPUT_MODE_CURRENT, WIDTH, HEIGHT, HERTZ * 1000);
    wl_output_send_done(r);
}

static int vsync(void *data)
{
    struct wl_resource *r, *next;
    struct timespec t;
    (void)data;
    clock_gettime(CLOCK_MONOTONIC, &t);
    wl_event_source_timer_update(tick, 1000 / HERTZ);
    wl_resource_for_each_safe(r, next, &waiting)
    {
        wl_callback_send_done(r, (uint32_t)(t.tv_sec * 1000 + t.tv_nsec / 1000000));
        wl_resource_destroy(r);
    }
    return 0;
}

int main(int argc, char **argv)
{
    struct wl_display *display = wl_display_create();
    if (argc < 2 || !display || wl_display_add_socket(display, argv[1])) {
        fputs("screen: no socket\n", stderr);
        return 1;
    }
    wl_list_init(&waiting);
    wl_display_init_shm(display);
    wl_global_create(display, &wl_compositor_interface, 3, NULL, bind_compositor);
    wl_global_create(display, &wl_shell_interface, 1, NULL, bind_shell);
    wl_global_create(display, &wl_output_interface, 2, NULL, bind_output);
    tick = wl_event_loop_add_timer(wl_display_get_event_loop(display), vsync, NULL);
    wl_event_source_timer_update(tick, 1);
    wl_display_run(display);
    return 0;
}
